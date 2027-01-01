use gtk4::{Snapshot, gdk, graphene, gsk, prelude::*};

// Match the direction of the stage composition, from cover toward text.
// The falloff reaches the viewport edges vertically. A solid cover must
// never produce a closed contour or a bright center of its own.
pub(in crate::ui) fn artwork_mask(snapshot: &Snapshot, bounds: &graphene::Rect) {
    let stops = [
        (0.0, 0.86),
        (0.24, 0.81),
        (0.45, 0.62),
        (0.67, 0.34),
        (0.84, 0.11),
        (1.0, 0.0),
    ]
    .map(|(stop, alpha)| gsk::ColorStop::new(stop, gdk::RGBA::new(1.0, 1.0, 1.0, alpha)));
    snapshot.append_linear_gradient(
        bounds,
        &graphene::Point::new(0.0, 0.0),
        &graphene::Point::new(bounds.width(), 0.0),
        &stops,
    );
}
