use std::{collections::HashSet, hash::Hash};

use super::{Endpoint, Favorites, Playlist, QobuzClient, Result, UserPlaylistsResult};

const PAGE_LIMIT: &str = "200";
const MAX_PAGES: usize = 50;
const MAX_ENTRIES: usize = 10_000;

#[derive(Default)]
struct Coverage<K> {
    total: Option<usize>,
    ids: HashSet<K>,
}

impl<K: Eq + Hash> Coverage<K> {
    fn append<T>(
        &mut self,
        offset: usize,
        page_offset: i64,
        total: i64,
        items: Vec<T>,
        output: &mut Vec<T>,
        id: impl Fn(&T) -> K,
    ) -> bool {
        let Ok(total) = usize::try_from(total) else {
            return false;
        };
        if self.total.is_some_and(|previous| previous != total) {
            return false;
        }
        self.total = Some(total);
        if output.len() == total && items.is_empty() {
            return true;
        }
        if usize::try_from(page_offset).ok() != Some(offset)
            || offset > output.len()
            || offset.saturating_add(items.len()) > total
            || offset.saturating_add(items.len()) > MAX_ENTRIES
        {
            return false;
        }
        let overlap = output.len().saturating_sub(offset);
        let before = output.len();
        for (index, item) in items.into_iter().enumerate() {
            let item_id = id(&item);
            if index < overlap {
                if output
                    .get(offset.saturating_add(index))
                    .is_none_or(|old| id(old) != item_id)
                {
                    return false;
                }
            } else {
                if !self.ids.insert(item_id) {
                    return false;
                }
                output.push(item);
            }
        }
        output.len() != before || output.len() == total
    }

    fn remaining(&self, length: usize) -> Option<usize> {
        (self.total != Some(length)).then_some(length)
    }
}

impl QobuzClient {
    pub async fn library_favorites(&self) -> Result<(Favorites, bool)> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::Favorites);
        collect_favorites(|offset| {
            let endpoint = &endpoint;
            async move {
                let offset = offset.to_string();
                self.get(
                    endpoint,
                    Some(&[("offset", &offset), ("limit", PAGE_LIMIT)]),
                )
                .await
            }
        })
        .await
    }

    pub async fn library_playlists(&self) -> Result<(Vec<Playlist>, bool)> {
        let endpoint = format!("{}{}", self.base_url, Endpoint::UserPlaylist);
        let mut playlists = Vec::new();
        let mut coverage = Coverage::default();
        for request in 0..MAX_PAGES {
            let offset = playlists.len();
            let response: Result<UserPlaylistsResult> = self
                .get(
                    &endpoint,
                    Some(&[("offset", &offset.to_string()), ("limit", PAGE_LIMIT)]),
                )
                .await;
            let response = match response {
                Ok(response) => response.playlists,
                Err(error) if request == 0 => return Err(error),
                Err(_) => break,
            };
            if !coverage.append(
                offset,
                response.offset,
                response.total,
                response.items,
                &mut playlists,
                |p| p.id,
            ) {
                break;
            }
            if coverage.remaining(playlists.len()).is_none() {
                return Ok((playlists, true));
            }
        }
        Ok((playlists, false))
    }
}

async fn collect_favorites<F>(mut fetch: impl FnMut(usize) -> F) -> Result<(Favorites, bool)>
where
    F: std::future::Future<Output = Result<Favorites>>,
{
    let mut result = Favorites::default();
    let mut albums = Coverage::default();
    let mut artists = Coverage::default();
    let mut tracks = Coverage::default();
    let mut offset = 0;
    for request in 0..MAX_PAGES {
        let page = match fetch(offset).await {
            Ok(page) => page,
            Err(error) if request == 0 => return Err(error),
            Err(_) => break,
        };
        let albums_ok = albums.append(
            offset,
            page.albums.offset,
            page.albums.total,
            page.albums.items,
            &mut result.albums.items,
            |item| item.id.clone(),
        );
        let artists_ok = artists.append(
            offset,
            page.artists.offset,
            page.artists.total,
            page.artists.items,
            &mut result.artists.items,
            |item| item.id,
        );
        let tracks_ok = tracks.append(
            offset,
            page.tracks.offset,
            page.tracks.total,
            page.tracks.items,
            &mut result.tracks.items,
            |item| item.id,
        );
        if !(albums_ok && artists_ok && tracks_ok) {
            break;
        }
        let next = [
            albums.remaining(result.albums.items.len()),
            artists.remaining(result.artists.items.len()),
            tracks.remaining(result.tracks.items.len()),
        ]
        .into_iter()
        .flatten()
        .min();
        let Some(next) = next else {
            return Ok((result, true));
        };
        if next <= offset {
            break;
        }
        offset = next;
    }
    Ok((result, false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::qobuz_models::track::Track;

    #[tokio::test]
    async fn favorites_paginates_and_marks_changed_or_repeated_pages_partial() -> Result<()> {
        for repeat in [false, true] {
            let (catalog, complete) = collect_favorites(|offset| async move {
                let mut favorites = Favorites::default();
                favorites.tracks.total = 627;
                favorites.tracks.offset = i64::try_from(offset)?;
                let start = if repeat { 0 } else { offset };
                favorites.tracks.items = (start..start.saturating_add(200).min(627))
                    .map(|id| Track {
                        id: u32::try_from(id).unwrap_or_default(),
                        ..Default::default()
                    })
                    .collect();
                Ok(favorites)
            })
            .await?;
            assert_eq!(complete, !repeat);
            assert_eq!(catalog.tracks.items.len(), if repeat { 200 } else { 627 });
        }
        Ok(())
    }

    #[tokio::test]
    async fn complete_empty_and_failed_later_page_are_distinct() -> Result<()> {
        let (_, complete) =
            collect_favorites(|_| std::future::ready(Ok(Favorites::default()))).await?;
        assert!(complete);
        let (data, complete) = collect_favorites(|offset| async move {
            if offset != 0 {
                return Err(crate::Error::Login);
            }
            let mut favorites = Favorites::default();
            favorites.tracks.total = 2;
            favorites.tracks.items.push(Track {
                id: 1,
                ..Default::default()
            });
            Ok(favorites)
        })
        .await?;
        assert!(!complete);
        assert_eq!(data.tracks.items.len(), 1);
        Ok(())
    }
}
