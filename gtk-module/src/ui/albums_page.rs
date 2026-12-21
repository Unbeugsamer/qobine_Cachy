use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use controls_module::models::{Album, AlbumSimple, Track};
use gtk4::{self as gtk, glib, prelude::*};
use libadwaita::prelude::BinExt;
use player_module::client::StreamClient;

use super::{
    album_detail_page::AlbumHeaderInfo,
    build_album_tile,
    grid_page::{FavoriteSort, GridPage},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Scope {
    #[default]
    All,
    Albums,
    Artists,
    Tracks,
}

impl Scope {
    fn includes_tracks(self) -> bool {
        matches!(self, Self::All | Self::Tracks)
    }
}

struct ResultTile {
    album: AlbumSimple,
    song: Option<String>,
    song_query: Option<Arc<str>>,
}

#[derive(Default)]
struct Library {
    albums: Vec<AlbumSimple>,
    favorite_titles: Vec<(String, String)>,
}

struct Results {
    tiles: Vec<ResultTile>,
    complete_albums: usize,
}

fn find_albums(
    library: &Library,
    query: &Arc<str>,
    scope: Scope,
    cached: impl Iterator<Item = Album>,
) -> Results {
    let mut tracks = HashMap::new();
    let mut complete = HashSet::new();
    if scope.includes_tracks() && !query.is_empty() {
        let saved: HashSet<_> = library
            .albums
            .iter()
            .map(|album| album.id.as_str())
            .collect();
        for album in cached.filter(|album| saved.contains(album.id.as_str())) {
            if usize::try_from(album.total_tracks).ok() == Some(album.tracks.len()) {
                complete.insert(album.id.clone());
            }
            if let Some(track) = album
                .tracks
                .into_iter()
                .find(|track| track_matches(&track.title, query))
            {
                tracks.insert(album.id, track.title);
            }
        }
        for (album_id, title) in &library.favorite_titles {
            if saved.contains(album_id.as_str()) && track_matches(title, query) {
                tracks
                    .entry(album_id.clone())
                    .or_insert_with(|| title.clone());
            }
        }
    }
    let tiles = library
        .albums
        .iter()
        .filter_map(|album| {
            let song = tracks.remove(&album.id);
            let metadata = query.is_empty()
                || match scope {
                    Scope::All => {
                        track_matches(&album.title, query)
                            || track_matches(&album.artist.name, query)
                    }
                    Scope::Albums => track_matches(&album.title, query),
                    Scope::Artists => track_matches(&album.artist.name, query),
                    Scope::Tracks => false,
                };
            (metadata || song.is_some()).then(|| ResultTile {
                album: album.clone(),
                song_query: song.as_ref().map(|_| query.clone()),
                song,
            })
        })
        .collect();
    Results {
        tiles,
        complete_albums: complete.len(),
    }
}

pub(super) fn fold(text: &str) -> String {
    glib::normalize(glib::casefold(text.trim()), glib::NormalizeMode::AllCompose).to_string()
}

pub(super) fn track_matches(title: &str, folded_query: &str) -> bool {
    fold(title).contains(folded_query)
}

struct Filter {
    grid: GridPage<ResultTile>,
    client: Arc<StreamClient>,
    library: RefCell<Arc<Library>>,
    query: RefCell<Arc<str>>,
    scope: Cell<Scope>,
    status: gtk::Label,
    task: RefCell<Option<glib::JoinHandle<()>>>,
    worker: Arc<tokio::sync::Semaphore>,
}

impl Filter {
    fn apply(self: &Rc<Self>) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
        let query = self.query.borrow().clone();
        let library = self.library.borrow().clone();
        if query.is_empty() {
            self.grid
                .load(find_albums(&library, &query, Scope::All, std::iter::empty()).tiles);
            self.status.set_visible(false);
            return;
        }
        let scope = self.scope.get();
        let account = self.client.account_id().ok().flatten();
        let client = self.client.clone();
        let view = Rc::downgrade(self);
        let worker = self.worker.clone();
        self.status.set_visible(scope.includes_tracks());
        self.status.set_label("Checking available track titles…");
        self.task
            .replace(Some(glib::MainContext::default().spawn_local(async move {
                glib::timeout_future(Duration::from_millis(150)).await;
                let Ok(permit) = worker.acquire_owned().await else {
                    return;
                };
                let Ok(results) = tokio::task::spawn_blocking(move || {
                    let _permit = permit;
                    let cached = account
                        .into_iter()
                        .flat_map(|account| client.cached_library_albums(account));
                    let count = library.albums.len();
                    (find_albums(&library, &query, scope, cached), count)
                })
                .await
                else {
                    return;
                };
                let Some(view) = view
                    .upgrade()
                    .filter(|view| view.client.account_id().ok().flatten() == account)
                else {
                    return;
                };
                let (results, albums) = results;
                view.grid.load(results.tiles);
                let no_results = view
                    .grid
                    .widget()
                    .child()
                    .and_downcast::<gtk::GridView>()
                    .and_then(|grid| grid.model())
                    .is_some_and(|model| model.n_items() == 0);
                if scope.includes_tracks() {
                    let label = if albums == 0 {
                        "No saved albums to search".into()
                    } else if results.complete_albums < albums {
                        format!(
                            "Partial track search · {} of {albums} album track lists cached",
                            results.complete_albums
                        )
                    } else {
                        "Search covers cached album track lists".into()
                    };
                    view.status.set_label(&label);
                    view.status.set_tooltip_text(Some(&label));
                } else if no_results {
                    view.status.set_label("No saved albums match this filter.");
                    view.status.set_tooltip_text(None);
                }
                view.status
                    .set_visible(scope.includes_tracks() || no_results);
            })));
    }
}

impl Drop for Filter {
    fn drop(&mut self) {
        if let Some(task) = self.task.get_mut().take() {
            task.abort();
        }
    }
}

pub struct AlbumsPage(Rc<Filter>);

impl AlbumsPage {
    pub fn widget(&self) -> &gtk::ScrolledWindow {
        self.0.grid.widget()
    }

    pub fn load(&self, albums: Vec<AlbumSimple>) {
        self.load_library(albums, &[]);
    }

    pub(super) fn load_library(&self, albums: Vec<AlbumSimple>, tracks: &[Track]) {
        self.0.library.replace(Arc::new(Library {
            albums,
            favorite_titles: tracks
                .iter()
                .filter_map(|track| Some((track.album_id.clone()?, track.title.clone())))
                .collect(),
        }));
        self.0.apply();
    }

    pub(super) fn clear(&self) {
        self.0.query.replace(Arc::from(""));
        self.load(Vec::new());
    }

    pub fn set_sort(&self, sort: FavoriteSort) {
        self.0.grid.set_sort(sort);
    }

    pub fn filter(&self, query: &str) {
        let query: Arc<str> = Arc::from(fold(query));
        if *self.0.query.borrow() != query {
            self.0.query.replace(query);
            self.0.apply();
        }
    }

    pub(super) fn scope_button(&self) -> gtk::DropDown {
        let button = gtk::DropDown::from_strings(&["All", "Albums", "Artists", "Tracks"]);
        button.add_css_class("album-search-scope");
        button.set_tooltip_text(Some(
            "Album filter scope. Track titles come from favorites and available cached details.",
        ));
        button.update_property(&[gtk::accessible::Property::Label("Search saved albums by")]);
        button.connect_selected_notify({
            let filter = Rc::downgrade(&self.0);
            move |button| {
                if let Some(filter) = filter.upgrade() {
                    filter.scope.set(match button.selected() {
                        1 => Scope::Albums,
                        2 => Scope::Artists,
                        3 => Scope::Tracks,
                        _ => Scope::All,
                    });
                    filter.apply();
                }
            }
        });
        button
    }

    pub(super) fn status(&self) -> &gtk::Label {
        &self.0.status
    }
}

pub fn new_albums_page(
    client: Arc<StreamClient>,
    on_open: Rc<dyn Fn(AlbumHeaderInfo)>,
) -> AlbumsPage {
    let grid = GridPage::new(
        1,
        8,
        gtk::Align::Start,
        |_: &ResultTile, _| true,
        |a: &ResultTile, b: &ResultTile| {
            fold(&a.album.artist.name)
                .cmp(&fold(&b.album.artist.name))
                .then_with(|| fold(&a.album.title).cmp(&fold(&b.album.title)))
        },
        |result: &ResultTile| {
            let tile = build_album_tile(&result.album);
            if let Some(title) = result.song.as_ref()
                && let Some(column) = tile.child().and_downcast::<gtk::Box>()
            {
                let hint = format!("Track · {title}");
                column.append(
                    &gtk::Label::builder()
                        .label(&hint)
                        .tooltip_text(&hint)
                        .xalign(0.0)
                        .ellipsize(gtk::pango::EllipsizeMode::End)
                        .max_width_chars(1)
                        .css_classes(["caption", "album-search-hint"])
                        .build(),
                );
            }
            tile.upcast()
        },
        move |result: &ResultTile| {
            on_open(AlbumHeaderInfo {
                id: result.album.id.clone(),
                song_query: result.song_query.clone(),
            });
        },
    );
    let status = gtk::Label::builder()
        .xalign(0.0)
        .visible(false)
        .accessible_role(gtk::AccessibleRole::Status)
        .margin_start(12)
        .margin_end(12)
        .margin_bottom(4)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(["caption", "dim-label"])
        .build();
    AlbumsPage(Rc::new(Filter {
        grid,
        client,
        library: RefCell::default(),
        query: RefCell::default(),
        scope: Cell::default(),
        status,
        task: RefCell::default(),
        worker: Arc::new(tokio::sync::Semaphore::new(1)),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use controls_module::models::Artist;

    #[test]
    fn album_filter_applies_scopes_and_keeps_real_track_titles() {
        let library = Library {
            albums: vec![
                AlbumSimple {
                    id: "a".into(),
                    title: "Night Songs".into(),
                    artist: Artist {
                        name: "Signal".into(),
                        ..Artist::default()
                    },
                    ..AlbumSimple::default()
                },
                AlbumSimple {
                    id: "b".into(),
                    title: "Harbor".into(),
                    artist: Artist {
                        name: "Écho".into(),
                        ..Artist::default()
                    },
                    ..AlbumSimple::default()
                },
            ],
            favorite_titles: vec![
                ("b".into(), "Nachtstraße".into()),
                ("missing".into(), "Night".into()),
            ],
        };
        let album = Album {
            id: "a".into(),
            total_tracks: 1,
            tracks: vec![Track {
                title: "Signals at Dawn".into(),
                ..Track::default()
            }],
            ..Album::default()
        };
        let search = |scope, query| {
            find_albums(
                &library,
                &Arc::from(fold(query)),
                scope,
                std::iter::once(album.clone()),
            )
        };
        let results = search(Scope::Tracks, "NACHTSTRASSE");
        assert_eq!(results.complete_albums, 1);
        assert_eq!(results.tiles.len(), 1);
        assert_eq!(results.tiles[0].song.as_deref(), Some("Nachtstraße"));
        assert_eq!(results.tiles[0].song_query.as_deref(), Some("nachtstrasse"));
        let results = search(Scope::All, "signals");
        assert_eq!(results.tiles[0].song.as_deref(), Some("Signals at Dawn"));
        assert!(search(Scope::Tracks, "night").tiles.is_empty());
        assert_eq!(search(Scope::Albums, "night").tiles[0].album.id, "a");
        assert!(search(Scope::Artists, "night").tiles.is_empty());
        assert_eq!(search(Scope::Artists, "E\u{301}CHO").tiles[0].album.id, "b");
        assert_eq!(search(Scope::Tracks, "").tiles.len(), 2);
    }
}
