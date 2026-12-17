use gtk4::{gdk, glib, prelude::*, subclass::prelude::ObjectSubclassIsExt};

pub(super) const DEFAULT_ANGLE: u16 = 136;
const WIDTH: u16 = 640;
const HEIGHT: u16 = 360;
pub(super) const MIN_ROTATION_MINUTES: u16 = 1;
pub(super) const MAX_ROTATION_MINUTES: u16 = 15;
pub(super) const SECONDS_PER_MINUTE: u16 = 60;
pub(super) const DEFAULT_ROTATION_PERIOD: u16 = 600;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Palette {
    pub angle: u16,
    pub dark: bool,
    pub amoled: bool,
    pub cover: Option<gdk::RGBA>,
    pub accent: gdk::RGBA,
}

impl Palette {
    pub fn texture(self) -> gdk::Texture {
        self.make_texture(WIDTH, HEIGHT)
    }

    fn make_texture(self, width: u16, height: u16) -> gdk::Texture {
        let (base, fallback, cover_strength, accent_strength): ([u8; 3], [u8; 3], f32, f32) =
            if self.amoled {
                ([0, 0, 0], [125, 137, 188], 0.13, 0.10)
            } else if self.dark {
                ([20, 27, 39], [125, 137, 188], 0.30, 0.25)
            } else {
                ([237, 242, 248], [131, 155, 196], 0.30, 0.23)
            };
        let cover = self.cover.map_or_else(|| fallback.map(f32::from), rgb);
        let accent = rgb(self.accent);
        let base = base.map(f32::from);
        let (sin, cos) = f32::from(self.angle % 360).to_radians().sin_cos();
        // Normalize the projection to reach both sides at every angle.
        let extent = cos.abs() + sin.abs();
        let stride = usize::from(width).saturating_mul(3);
        let mut pixels = Vec::with_capacity(stride.saturating_mul(usize::from(height)));
        for row in 0..height {
            let y = 2.0 * f32::from(row) / f32::from(height) - 1.0;
            for column in 0..width {
                let x = 2.0 * f32::from(column) / f32::from(width) - 1.0;
                let u = (x * sin - y * cos) / extent;
                let v = (x * cos + y * sin) / extent;
                // Broad opposing washes with a curved transition. The small
                // transverse variation prevents a single family of straight isolines.
                let curved = u + 0.32 * v * v - 0.18 * v;
                let cover_weight =
                    cover_strength * smooth(0.52 - curved * 0.75) * (1.0 - 0.18 * v * v);
                let accent_weight =
                    accent_strength * smooth(0.53 + curved * 0.73) * (1.0 - 0.16 * v * v);
                let noise = noise(column, row);
                for ((base, cover), accent) in base.into_iter().zip(cover).zip(accent) {
                    let channel =
                        base + (cover - base) * cover_weight + (accent - base) * accent_weight;
                    pixels.push(
                        num_traits::cast((channel + noise).clamp(0.0, 255.0).floor())
                            .unwrap_or_default(),
                    );
                }
            }
        }
        gdk::MemoryTexture::new(
            i32::from(width),
            i32::from(height),
            gdk::MemoryFormat::R8g8b8,
            &glib::Bytes::from_owned(pixels),
            stride,
        )
        .upcast()
    }
}

mod imp {
    use std::cell::{Cell, RefCell};

    use gtk4::{gdk, glib, graphene, prelude::*, subclass::prelude::*};

    use super::Palette;

    #[derive(Default)]
    pub struct RotatingBackdrop {
        pub(super) palette: Cell<Option<Palette>>,
        pub(super) texture: RefCell<Option<gdk::Texture>>,
        pub(super) start: Cell<u16>,
        pub(super) offset: Cell<f64>,
        pub(super) previous_frame: Cell<Option<i64>>,
        pub(super) period: Cell<u16>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RotatingBackdrop {
        const NAME: &'static str = "QobineRotatingBackdrop";
        type Type = super::RotatingBackdrop;
        type Interfaces = (gdk::Paintable,);
    }

    impl ObjectImpl for RotatingBackdrop {}

    impl PaintableImpl for RotatingBackdrop {
        fn snapshot(&self, snapshot: &gdk::Snapshot, width: f64, height: f64) {
            let Some(snapshot) = snapshot.downcast_ref::<gtk4::Snapshot>() else {
                return;
            };
            let texture = self.texture.borrow();
            let Some(texture) = texture.as_ref() else {
                return;
            };
            let Some(width) = num_traits::cast::<_, f32>(width) else {
                return;
            };
            let Some(height) = num_traits::cast::<_, f32>(height) else {
                return;
            };
            let angle = (f64::from(self.start.get()) + self.offset.get()).rem_euclid(360.0);
            let angle = num_traits::cast::<_, f32>(angle).unwrap_or_default();
            let (sin, cos) = angle.to_radians().sin_cos();
            // Same normalized projection as the static backdrop. Overscan
            // half a texel to keep filtered edges outside the viewport.
            let extent = (sin.abs() + cos.abs()) * 1.002;
            snapshot.push_clip(&graphene::Rect::new(0.0, 0.0, width, height));
            snapshot.save();
            snapshot.translate(&graphene::Point::new(width / 2.0, height / 2.0));
            snapshot.scale(width * extent / 2.0, height * extent / 2.0);
            snapshot.rotate(angle - 90.0);
            snapshot.append_texture(texture, &graphene::Rect::new(-1.0, -1.0, 2.0, 2.0));
            snapshot.restore();
            snapshot.pop();
        }
    }
}

glib::wrapper! {
    pub struct RotatingBackdrop(ObjectSubclass<imp::RotatingBackdrop>)
        @implements gdk::Paintable;
}

impl RotatingBackdrop {
    pub(super) fn set_palette(&self, palette: Palette) {
        let data = self.imp();
        if data.start.replace(palette.angle) != palette.angle {
            data.offset.set(0.0);
            self.pause();
        }
        let field = Palette {
            angle: 90,
            ..palette
        };
        if data.palette.replace(Some(field)) != Some(field) {
            data.texture.replace(Some(field.make_texture(WIDTH, WIDTH)));
        }
        self.invalidate_contents();
    }

    pub(super) fn set_period(&self, period: u16) {
        self.imp().period.set(period);
    }

    pub(super) fn advance(&self, frame_time: i64) {
        let data = self.imp();
        let Some(previous) = data.previous_frame.get() else {
            data.previous_frame.set(Some(frame_time));
            return;
        };
        let elapsed = frame_time.saturating_sub(previous);
        // Keep backdrop filtering bounded at about 15 Hz. At the shortest
        // period the backdrop advances about 0.4° per nominal frame.
        if elapsed < 60_000 {
            return;
        }
        data.previous_frame.set(Some(frame_time));
        if elapsed <= 250_000 {
            let elapsed = num_traits::cast::<_, f64>(elapsed).unwrap_or_default();
            let steps = 360.0 * elapsed / (1_000_000.0 * f64::from(data.period.get()));
            data.offset
                .set((data.offset.get() + steps).rem_euclid(360.0));
            self.invalidate_contents();
        }
    }

    pub(super) fn pause(&self) {
        self.imp().previous_frame.set(None);
    }

    pub(super) fn clear(&self) {
        let data = self.imp();
        self.pause();
        data.offset.set(0.0);
        data.palette.set(None);
        data.texture.replace(None);
    }

    #[cfg(test)]
    pub(super) fn fixture(&self) -> (f64, Option<gdk::Texture>) {
        let data = self.imp();
        (
            (f64::from(data.start.get()) + data.offset.get()).rem_euclid(360.0),
            data.texture.borrow().clone(),
        )
    }
}

fn rgb(color: gdk::RGBA) -> [f32; 3] {
    [color.red(), color.green(), color.blue()].map(|channel| channel.clamp(0.0, 1.0) * 255.0)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn noise(x: u16, y: u16) -> f32 {
    // A repeatable, spatially decorrelated threshold for stochastic
    // rounding. Adjacent pixels mix neighboring 8-bit levels in proportion
    // to the fractional channel value. No time input or per-frame work.
    let mut hash = u32::from(x) | (u32::from(y) << 16);
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0x7feb_352d);
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x846c_a68b);
    hash ^= hash >> 16;
    f32::from(u16::try_from(hash >> 16).unwrap_or_default()) / 65536.0
}
