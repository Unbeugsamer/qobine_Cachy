use gtk4::{self as gtk, gio, glib, prelude::*};

use super::DetailType;

pub(in crate::ui) struct DetailHeading {
    bar: gtk::Box,
    pub subtitle: Option<gtk::Label>,
    focus_pairs: Vec<(glib::WeakRef<gtk::Widget>, gtk::Widget)>,
}

impl DetailHeading {
    pub(super) fn new(
        title: &gtk::Label,
        artwork: &gtk::Picture,
        kind: &DetailType,
        buttons: &[gtk::Button],
        favorite: &gtk::Button,
        expanded_menu: &gtk::MenuButton,
        (menu, track_actions): (&gio::Menu, &gio::SimpleActionGroup),
    ) -> Self {
        let bar = gtk::Box::builder()
            .spacing(8)
            .margin_start(12)
            .margin_end(12)
            .css_classes([
                "fusion-detail-sticky",
                "design-control-group",
                "detail-actions",
            ])
            .build();
        let thumbnail = gtk::Overlay::builder()
            .overflow(gtk::Overflow::Hidden)
            .width_request(38)
            .height_request(38)
            .valign(gtk::Align::Center)
            .can_target(false)
            .css_classes(["detail-thumbnail"])
            .build();
        let icon = match kind {
            DetailType::Album(_) => "media-optical-symbolic",
            DetailType::Artist(_) => {
                thumbnail.add_css_class("detail-thumbnail-portrait");
                "avatar-default-symbolic"
            }
            DetailType::Playlist(_) => "view-list-symbolic",
        };
        thumbnail.set_child(Some(&gtk::Image::from_icon_name(icon)));
        let picture = gtk::Picture::builder()
            .content_fit(gtk::ContentFit::Cover)
            .can_target(false)
            .build();
        artwork
            .bind_property("paintable", &picture, "paintable")
            .sync_create()
            .build();
        thumbnail.add_overlay(&picture);
        bar.append(&thumbnail);

        let name = label("sticky-detail-title");
        name.set_accessible_role(gtk::AccessibleRole::Heading);
        for property in ["label", "tooltip-text"] {
            title
                .bind_property("label", &name, property)
                .sync_create()
                .build();
        }
        let text = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .build();
        text.append(&name);
        let subtitle = matches!(kind, DetailType::Album(_)).then(|| {
            let artist = label("sticky-detail-artist");
            artist
                .bind_property("label", &artist, "tooltip-text")
                .sync_create()
                .build();
            text.append(&artist);
            artist
        });
        bar.append(&text);

        let mut focus_pairs = Vec::new();
        if let Some(play) = buttons.first() {
            let proxy = gtk::Button::builder()
                .label("Play")
                .css_classes(["suggested-action"])
                .build();
            bind_button(play, &proxy);
            bar.append(&proxy);
            focus_pairs.push((play.upcast_ref::<gtk::Widget>().downgrade(), proxy.upcast()));
        }
        let star = gtk::Button::builder()
            .icon_name("non-starred-symbolic")
            .build();
        bind_button(favorite, &star);
        favorite
            .bind_property("icon-name", &star, "icon-name")
            .sync_create()
            .build();
        let describe_star = |star: &gtk::Button| {
            let title = if star.icon_name().as_deref() == Some("starred-symbolic") {
                "Remove from favorites"
            } else {
                "Add to favorites"
            };
            star.set_tooltip_text(Some(title));
            star.update_property(&[gtk::accessible::Property::Label(title)]);
        };
        describe_star(&star);
        star.connect_icon_name_notify(describe_star);
        bar.append(&star);
        focus_pairs.push((
            favorite.upcast_ref::<gtk::Widget>().downgrade(),
            star.upcast(),
        ));

        let more = gtk::MenuButton::builder()
            .icon_name("view-more-symbolic")
            .tooltip_text("More actions")
            .build();
        more.update_property(&[gtk::accessible::Property::Label("More actions")]);
        more.insert_action_group("tracks", Some(track_actions));
        let model = gio::Menu::new();
        let extras = gio::Menu::new();
        let extra_actions = gio::SimpleActionGroup::new();
        for (index, button) in buttons.iter().enumerate().skip(1) {
            let action_name = format!("extra-{index}");
            let action = gio::SimpleAction::new(&action_name, None);
            let enabled = glib::clone!(
                #[weak]
                action,
                #[weak]
                button,
                move || {
                    action.set_enabled(button.is_visible() && button.is_sensitive());
                }
            );
            enabled();
            button.connect_visible_notify({
                let enabled = enabled.clone();
                move |_| enabled()
            });
            button.connect_sensitive_notify(move |_| enabled());
            action.connect_activate(glib::clone!(
                #[weak]
                button,
                move |_, _| button.emit_clicked()
            ));
            extra_actions.add_action(&action);
            let label = button.label().or_else(|| button.tooltip_text());
            let item = gio::MenuItem::new(label.as_deref(), Some(&format!("detail.{action_name}")));
            item.set_attribute_value("hidden-when", Some(&"action-disabled".to_variant()));
            extras.append_item(&item);
            focus_pairs.push((
                button.upcast_ref::<gtk::Widget>().downgrade(),
                more.clone().upcast(),
            ));
        }
        if extras.n_items() != 0 {
            model.append_section(None, &extras);
        }
        model.append_section(None, menu);
        more.insert_action_group("detail", Some(&extra_actions));
        more.set_create_popup_func(move |button| button.set_menu_model(Some(&model)));
        bar.append(&more);
        focus_pairs.push((
            expanded_menu.upcast_ref::<gtk::Widget>().downgrade(),
            more.upcast(),
        ));

        Self {
            bar,
            subtitle,
            focus_pairs,
        }
    }

    pub(super) fn follow(
        self,
        body: &gtk::Stack,
        hero: &gtk::Stack,
        scroller: &gtk::ScrolledWindow,
    ) -> gtk::Overlay {
        let pinned = libadwaita::Clamp::builder()
            .maximum_size(1180)
            .tightening_threshold(1000)
            .valign(gtk::Align::Start)
            .visible(false)
            .css_classes(["fusion-detail-pinned"])
            .child(&self.bar)
            .build();
        let overlay = gtk::Overlay::new();
        overlay.set_child(Some(body));
        overlay.add_overlay(&pinned);

        let focus_pairs: Vec<_> = self
            .focus_pairs
            .into_iter()
            .map(|(from, to)| (from, to.downgrade()))
            .collect();
        let update = glib::clone!(
            #[weak]
            scroller,
            #[weak]
            hero,
            #[weak]
            pinned,
            move || {
                let adjustment = scroller.vadjustment();
                let was_pinned = pinned.is_visible();
                let fusion = scroller
                    .root()
                    .is_some_and(|root| root.has_css_class("fusion-style"));
                // The hero slot keeps measuring its expanded child after the swap.
                // Separate enter and exit thresholds avoid oscillation during layout.
                let threshold = f64::from(hero.height().saturating_sub(62).max(24));
                let offset = adjustment.value() - adjustment.lower();
                let pin = fusion
                    && scroller.is_mapped()
                    && offset >= threshold - if was_pinned { 8.0 } else { 0.0 };
                if pin == was_pinned {
                    return;
                }

                let focus = scroller.root().and_then(|root| root.focus());
                let target = focus.and_then(|focus| {
                    focus_pairs.iter().rev().find_map(|(full, compact)| {
                        let (from, to) = if pin {
                            (full, compact)
                        } else {
                            (compact, full)
                        };
                        let from = from.upgrade()?;
                        (focus == from || focus.is_ancestor(&from))
                            .then(|| to.upgrade())
                            .flatten()
                    })
                });
                hero.set_visible_child_name(if pin { "compact" } else { "expanded" });
                pinned.set_visible(pin);
                if let Some(target) = target {
                    target.grab_focus();
                }
            }
        );
        scroller.connect_map({
            let update = update.clone();
            move |_| update()
        });
        let adjustment = scroller.vadjustment();
        adjustment.connect_value_changed({
            let update = update.clone();
            move |_| update()
        });
        adjustment.connect_changed({
            let update = update.clone();
            move |_| update()
        });
        super::super::frosted::observe_window(&overlay, move |_| update());
        overlay
    }
}

fn label(class: &str) -> gtk::Label {
    gtk::Label::builder()
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .max_width_chars(40)
        .css_classes([class])
        .build()
}

fn bind_button(original: &gtk::Button, compact: &gtk::Button) {
    for property in ["sensitive", "visible"] {
        original
            .bind_property(property, compact, property)
            .sync_create()
            .build();
    }
    compact.connect_clicked(glib::clone!(
        #[weak]
        original,
        move |_| original.emit_clicked()
    ));
}
