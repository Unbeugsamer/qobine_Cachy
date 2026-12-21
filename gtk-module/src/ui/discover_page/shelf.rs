use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gtk::{gdk, glib, prelude::*};
use gtk4 as gtk;
use libadwaita::{self as adw, prelude::AnimationExt};

mod sizing;

pub(super) fn build_shelf(
    label: &gtk::Label,
    shelf: &gtk::ScrolledWindow,
    filter: Option<&gtk::MenuButton>,
    caption: Option<&gtk::Label>,
) -> gtk::Box {
    let section = super::column(super::SHELF_SPACING);
    section.add_css_class("discover-shelf");
    // GTK omits Automatic scrollbars from the vertical size request.
    // Allocate the rail below the viewport with the same adjustment.
    shelf.set_hscrollbar_policy(gtk::PolicyType::External);
    shelf.set_propagate_natural_height(true);
    sizing::bind(shelf);
    let rail = gtk::Scrollbar::new(gtk::Orientation::Horizontal, Some(&shelf.hadjustment()));
    rail.update_property(&[gtk::accessible::Property::Label(
        "Scroll music row horizontally",
    )]);
    rail.set_visible(false);
    route_scrollbar_wheel(&rail);
    section.append(&shelf_heading(label, shelf, filter, &rail));
    if let Some(caption) = caption {
        section.append(caption);
    }
    section.append(shelf);
    section.append(&rail);
    section
}

fn shelf_heading(
    label: &gtk::Label,
    shelf: &gtk::ScrolledWindow,
    filter: Option<&gtk::MenuButton>,
    rail: &gtk::Scrollbar,
) -> gtk::Box {
    let header = gtk::Box::new(
        gtk::Orientation::Horizontal,
        if filter.is_some() { 12 } else { 8 },
    );
    label.set_hexpand(true);
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    label.set_tooltip_text(Some(label.label().as_str()));
    header.append(label);
    let spacer = gtk::Box::builder().hexpand(true).visible(false).build();
    if let Some(filter) = filter {
        header.append(&spacer);
        header.append(filter);
    }
    if let Some(buttons) = shelf_controls(shelf, rail) {
        header.append(&buttons);
        crate::ui::frosted::observe_window(&header, {
            let header = header.downgrade();
            let title = label.downgrade();
            let buttons = buttons.downgrade();
            let spacer = spacer.downgrade();
            let filter = filter.map(gtk::MenuButton::downgrade);
            move |window| {
                let (Some(header), Some(title), Some(buttons)) =
                    (header.upgrade(), title.upgrade(), buttons.upgrade())
                else {
                    return;
                };
                let adjacent =
                    window.has_css_class("glass-family") && !window.has_css_class("fusion-style");
                let filter = filter.as_ref().and_then(glib::WeakRef::upgrade);
                let anchor: &gtk::Widget =
                    if let Some(filter) = filter.as_ref().filter(|_| !adjacent) {
                        filter.upcast_ref()
                    } else {
                        title.upcast_ref()
                    };
                if buttons.prev_sibling().as_ref() != Some(anchor) {
                    header.reorder_child_after(&buttons, Some(anchor));
                }
                title.set_hexpand(!adjacent);
                if let Some(spacer) = spacer.upgrade() {
                    spacer.set_visible(adjacent);
                }
            }
        });
    }
    header
}

fn shelf_controls(shelf: &gtk::ScrolledWindow, rail: &gtk::Scrollbar) -> Option<gtk::Box> {
    let row = shelf.child().and_downcast::<gtk::Viewport>()?.child()?;
    row.set_margin_top(3);
    row.set_margin_bottom(6);
    let adjustment = shelf.hadjustment();
    let animation = Rc::new(RefCell::new(None::<adw::TimedAnimation>));
    let animating = Rc::new(Cell::new(false));
    let pause = {
        let animation = animation.clone();
        move || {
            let previous = animation.take();
            if let Some(previous) = previous {
                previous.pause();
            }
        }
    };
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    buttons.set_visible(false);
    buttons.add_css_class("discover-shelf-controls");
    let previous = gtk::Button::from_icon_name("go-previous-symbolic");
    let next = gtk::Button::from_icon_name("go-next-symbolic");
    for (button, label, direction) in [
        (&previous, "Show previous items", -1.0),
        (&next, "Show more items", 1.0),
    ] {
        button.set_tooltip_text(Some(label));
        button.update_property(&[gtk::accessible::Property::Label(label)]);
        button.add_css_class("flat");
        button.connect_clicked(glib::clone!(
            #[weak]
            adjustment,
            #[weak]
            row,
            #[weak]
            shelf,
            #[strong]
            animation,
            #[strong]
            animating,
            #[strong]
            pause,
            move |_| {
                let origin = animation
                    .borrow()
                    .as_ref()
                    .map_or_else(|| adjustment.value(), adw::TimedAnimation::value_to);
                pause();
                let cards = std::iter::successors(row.first_child(), gtk::Widget::next_sibling)
                    .filter(WidgetExt::should_layout)
                    .filter_map(|card| card.compute_bounds(&row))
                    .map(|bounds| f64::from(bounds.x()) + adjustment.lower());
                let end = (adjustment.upper() - adjustment.page_size()).max(adjustment.lower());
                let target = shelf_target(
                    cards,
                    origin,
                    adjustment.lower(),
                    end,
                    adjustment.page_size(),
                    direction,
                );
                let motion = shelf
                    .root()
                    .and_downcast::<adw::ApplicationWindow>()
                    .is_some_and(|window| {
                        window.has_css_class("motion-normal")
                            || window.has_css_class("motion-enhanced")
                    });
                if !motion || (target - adjustment.value()).abs() <= 1.0 {
                    adjustment.set_value(target);
                    return;
                }
                let callback = adw::CallbackAnimationTarget::new(glib::clone!(
                    #[weak]
                    adjustment,
                    #[strong]
                    animating,
                    move |value| {
                        animating.set(true);
                        adjustment.set_value(value);
                        animating.set(false);
                    }
                ));
                let next =
                    adw::TimedAnimation::new(&shelf, adjustment.value(), target, 180, callback);
                next.set_easing(adw::Easing::EaseOutCubic);
                let running = Rc::downgrade(&animation);
                next.connect_done(move |_| {
                    if let Some(running) = running.upgrade() {
                        running.take();
                    }
                });
                animation.replace(Some(next.clone()));
                next.play();
            }
        ));
        buttons.append(button);
    }
    let refresh = {
        let buttons = buttons.downgrade();
        let rail = rail.downgrade();
        let previous = previous.downgrade();
        let next = next.downgrade();
        move |adjustment: &gtk::Adjustment| {
            let max = adjustment.upper() - adjustment.page_size();
            if let Some(rail) = rail.upgrade() {
                rail.set_visible(max - adjustment.lower() > 1.0);
            }
            if let (Some(buttons), Some(previous), Some(next)) =
                (buttons.upgrade(), previous.upgrade(), next.upgrade())
            {
                buttons.set_visible(max - adjustment.lower() > 1.0);
                previous.set_sensitive(adjustment.value() > adjustment.lower() + 1.0);
                next.set_sensitive(adjustment.value() < max - 1.0);
            }
        }
    };
    refresh(&adjustment);
    adjustment.connect_changed({
        let pause = pause.clone();
        let refresh = refresh.clone();
        move |adjustment| {
            pause();
            refresh(adjustment);
        }
    });
    adjustment.connect_value_changed({
        let pause = pause.clone();
        move |adjustment| {
            // Touchpad, keyboard and scrollbars keep their normal GTK behavior.
            if !animating.get() {
                pause();
            }
            refresh(adjustment);
        }
    });
    crate::ui::frosted::observe_window(shelf, {
        let pause = pause.clone();
        move |window| {
            if !window.has_css_class("motion-normal") && !window.has_css_class("motion-enhanced") {
                pause();
            }
        }
    });
    shelf.connect_unmap(move |_| pause());
    Some(buttons)
}

fn route_scrollbar_wheel(rail: &gtk::Scrollbar) {
    // GtkRange maps a wheel over its slider to the range's axis. Capture
    // vertical input before the horizontal scrollbar can reinterpret it.
    // The shelf and the scrollbar still handle horizontal input natively.
    let route = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
    route.set_name(Some("discover-scrollbar-wheel"));
    route.set_propagation_phase(gtk::PropagationPhase::Capture);
    route.connect_scroll(glib::clone!(
        #[weak]
        rail,
        #[upgrade_or]
        glib::Propagation::Proceed,
        move |controller, dx, dy| {
            if !vertical_scrollbar_input(dx, dy, controller.current_event_state()) {
                return glib::Propagation::Proceed;
            }
            let Some(page) = rail
                .ancestor(gtk::ScrolledWindow::static_type())
                .and_downcast::<gtk::ScrolledWindow>()
            else {
                return glib::Propagation::Proceed;
            };
            let vertical = page.vadjustment();
            // Match GtkScrolledWindow's wheel step and surface delta scaling.
            let step = if controller.unit() == gdk::ScrollUnit::Surface {
                2.5
            } else {
                vertical.page_size().powf(2.0 / 3.0)
            };
            vertical.set_value(vertical.value() + dy * step);
            glib::Propagation::Stop
        }
    ));
    rail.add_controller(route);
}

fn vertical_scrollbar_input(dx: f64, dy: f64, state: gdk::ModifierType) -> bool {
    dy.abs() > dx.abs() && !state.contains(gdk::ModifierType::SHIFT_MASK)
}

#[test]
fn scrollbar_routes_only_vertical_unshifted_deltas() {
    assert!(vertical_scrollbar_input(
        0.0,
        1.0,
        gdk::ModifierType::empty()
    ));
    assert!(vertical_scrollbar_input(
        0.3,
        -0.8,
        gdk::ModifierType::empty()
    ));
    assert!(!vertical_scrollbar_input(
        1.0,
        0.1,
        gdk::ModifierType::empty()
    ));
    assert!(!vertical_scrollbar_input(
        0.0,
        1.0,
        gdk::ModifierType::SHIFT_MASK
    ));
}

fn shelf_target(
    cards: impl Iterator<Item = f64>,
    current: f64,
    start: f64,
    end: f64,
    page: f64,
    direction: f64,
) -> f64 {
    let edge = if direction > 0.0 { end } else { start };
    if direction < 0.0 && current - page <= start {
        return start;
    }
    cards
        .map(|card| (card, (card - current) * direction))
        .filter(|&(card, step)| step > 1.0 && (card - edge) * direction < 0.0)
        // Prefer the last edge within one viewport. If even one card is
        // wider than the viewport, use the next available edge.
        .min_by(|&(_, a), &(_, b)| {
            (a > page)
                .cmp(&(b > page))
                .then_with(|| (a - page).abs().total_cmp(&(b - page).abs()))
        })
        .map_or(edge, |(card, _)| card)
}

#[test]
fn shelf_navigation_respects_card_edges_and_final_items() {
    let cards = || [0.0, 120.0, 270.0, 394.0, 530.0, 638.0].into_iter();
    assert_eq!(shelf_target(cards(), 0.0, 0.0, 480.0, 260.0, 1.0), 120.0);
    assert_eq!(shelf_target(cards(), 120.0, 0.0, 480.0, 260.0, 1.0), 270.0);
    assert_eq!(shelf_target(cards(), 270.0, 0.0, 480.0, 260.0, 1.0), 394.0);
    assert_eq!(shelf_target(cards(), 394.0, 0.0, 480.0, 260.0, 1.0), 480.0);
    assert_eq!(shelf_target(cards(), 480.0, 0.0, 480.0, 260.0, -1.0), 270.0);
    assert_eq!(shelf_target(cards(), 120.0, 0.0, 480.0, 260.0, -1.0), 0.0);
}
