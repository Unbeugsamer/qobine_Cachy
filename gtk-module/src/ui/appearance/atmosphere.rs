use gtk4::{gdk, glib, prelude::*};

pub(super) const DEFAULT_ANGLE: u16 = 136;
const WIDTH: u16 = 640;
const HEIGHT: u16 = 360;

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
        let stride = usize::from(WIDTH).saturating_mul(3);
        let mut pixels = Vec::with_capacity(stride.saturating_mul(usize::from(HEIGHT)));
        for row in 0..HEIGHT {
            let y = 2.0 * f32::from(row) / f32::from(HEIGHT) - 1.0;
            for column in 0..WIDTH {
                let x = 2.0 * f32::from(column) / f32::from(WIDTH) - 1.0;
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
            i32::from(WIDTH),
            i32::from(HEIGHT),
            gdk::MemoryFormat::R8g8b8,
            &glib::Bytes::from_owned(pixels),
            stride,
        )
        .upcast()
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
