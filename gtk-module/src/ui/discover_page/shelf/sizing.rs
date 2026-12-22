use std::{cell::Cell, rc::Rc};

use gtk::{glib, prelude::*};
use gtk4 as gtk;
use libadwaita as adw;
use num_traits::ToPrimitive;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Contents {
    Albums,
    Banners,
    Portraits,
    Shortcuts,
}

impl Contents {
    fn dimensions(self) -> (i32, i32) {
        match self {
            Self::Albums | Self::Portraits => (160, 6),
            Self::Banners => (240, 4),
            Self::Shortcuts => (255, 3),
        }
    }

    fn artwork(self) -> Option<&'static str> {
        match self {
            Self::Albums => Some("library-cover"),
            Self::Banners => Some("discover-playlist-artwork"),
            Self::Portraits => Some("gallery-portrait"),
            Self::Shortcuts => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Geometry {
    gap: i32,
    card: i32,
}

impl Geometry {
    fn fit(contents: Contents, viewport: i32, gap: i32) -> Self {
        let (minimum, maximum) = contents.dimensions();
        let count = viewport
            .saturating_add(16)
            .checked_div(minimum)
            .unwrap_or(1)
            .clamp(1, maximum);
        let gaps = gap.saturating_mul(count.saturating_sub(1));
        Self {
            gap,
            card: viewport
                .saturating_sub(gaps)
                .checked_div(count)
                .unwrap_or(viewport),
        }
    }
}

pub(super) fn bind(shelf: &gtk::ScrolledWindow) {
    let kind = if shelf.has_css_class("discover-album-shelf") {
        Contents::Albums
    } else if shelf.has_css_class("discover-banner-shelf") {
        Contents::Banners
    } else if shelf.has_css_class("discover-portrait-shelf") {
        Contents::Portraits
    } else if shelf.has_css_class("discover-shortcut-shelf") {
        Contents::Shortcuts
    } else {
        return;
    };
    let Some(row) = shelf
        .child()
        .and_downcast::<gtk::Viewport>()
        .and_then(|viewport| viewport.child().and_downcast::<gtk::Box>())
    else {
        return;
    };
    let spacing = row.spacing();
    let policy = Rc::new(Cell::new(false));
    let previous = Cell::new(None);
    let adjustment = shelf.hadjustment();
    let update = Rc::new({
        let shelf = shelf.downgrade();
        let row = row.downgrade();
        let policy = policy.clone();
        move |adjustment: &gtk::Adjustment| {
            let (Some(shelf), Some(row)) = (shelf.upgrade(), row.upgrade()) else {
                return;
            };
            let width = adjustment.page_size().to_i32().unwrap_or_default();
            let window = shelf.root().and_downcast::<gtk::Window>();
            let gap = if window.is_some_and(|window| window.has_css_class("compact")) {
                12
            } else {
                16
            };
            let geometry = (policy.get() && width > 0).then(|| Geometry::fit(kind, width, gap));
            if previous.replace(geometry) == geometry {
                return;
            }
            if geometry.is_some() {
                row.add_css_class("has-adaptive-cards");
            } else {
                row.remove_css_class("has-adaptive-cards");
            }
            row.set_spacing(geometry.map_or(spacing, |size| size.gap));
            for card in std::iter::successors(row.first_child(), WidgetExt::next_sibling) {
                let width = geometry.map_or(-1, |size| size.card);
                card.set_width_request(width);
                if kind == Contents::Banners
                    && let Some(tile) = card
                        .downcast_ref::<gtk::Button>()
                        .and_then(gtk::Button::child)
                {
                    let margin = if geometry.is_some() { 0 } else { 12 };
                    tile.set_margin_start(margin);
                    tile.set_margin_end(margin);
                    tile.set_margin_top(margin);
                    tile.set_margin_bottom(margin);
                }
                if let Some(clamp) = card.downcast_ref::<adw::Clamp>() {
                    let limit = geometry.map_or(
                        if kind == Contents::Portraits {
                            128
                        } else {
                            256
                        },
                        |size| size.card,
                    );
                    clamp.set_maximum_size(limit);
                    clamp.set_tightening_threshold(limit);
                }
                if let Some(artwork) = kind.artwork().and_then(|class| find_child(&card, class)) {
                    let (width, height) = geometry.map_or((-1, -1), |size| match kind {
                        Contents::Banners => (size.card, size.card.saturating_mul(20) / 51),
                        Contents::Portraits => {
                            let side = size.card.saturating_mul(76) / 100;
                            (side, side)
                        }
                        _ => (size.card, size.card),
                    });
                    artwork.set_size_request(width, height);
                }
            }
        }
    });
    let refresh = {
        let adjustment = adjustment.downgrade();
        let pending = Rc::new(Cell::new(false));
        move || {
            if pending.replace(true) {
                return;
            }
            let (adjustment, pending, update) =
                (adjustment.clone(), pending.clone(), update.clone());
            // GtkViewport can publish the new width while allocating its child.
            // Change requests after that allocation and coalesce repeated notifications.
            glib::idle_add_local_full(glib::Priority::HIGH_IDLE, move || {
                pending.set(false);
                if let Some(adjustment) = adjustment.upgrade() {
                    update(&adjustment);
                }
                glib::ControlFlow::Break
            });
        }
    };
    adjustment.connect_page_size_notify({
        let refresh = refresh.clone();
        move |_| refresh()
    });
    crate::ui::frosted::observe_window(shelf, {
        move |window| {
            let explicit_cover_size = kind == Contents::Albums
                && [
                    "album-tile-size-small",
                    "album-tile-size-medium",
                    "album-tile-size-large",
                ]
                .into_iter()
                .any(|class| window.has_css_class(class));
            policy.set(window.has_css_class("viewport-shelves") && !explicit_cover_size);
            refresh();
        }
    });
}

fn find_child(widget: &gtk::Widget, class: &str) -> Option<gtk::Widget> {
    if widget.has_css_class(class) {
        return Some(widget.clone());
    }
    std::iter::successors(widget.first_child(), WidgetExt::next_sibling)
        .find_map(|child| find_child(&child, class))
}

#[cfg(test)]
mod tests {
    use super::{Contents, Geometry};

    #[test]
    fn cards_fill_only_complete_columns() {
        for (contents, limit) in [(Contents::Albums, 6), (Contents::Banners, 4)] {
            for width in [460, 1040, 1300, 1650, 2270, 3540] {
                let size = Geometry::fit(contents, width, 16);
                let full = (width + size.gap) / (size.card + size.gap);
                assert!((1..=limit).contains(&full));
                assert!(width - full * size.card - (full - 1) * size.gap < size.gap);
            }
        }
    }
}
