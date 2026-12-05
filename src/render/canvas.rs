//! An opaque RGBA framebuffer.

use crate::color::Color;

/// Pixels in row major order, four bytes each: red, green, blue, alpha.
#[derive(Default)]
pub struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl std::fmt::Debug for Canvas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Canvas({}x{})", self.width, self.height)
    }
}

impl Canvas {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Raw RGBA bytes, `width * height * 4` long.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// The color at a device pixel, or transparent when out of bounds.
    pub fn get(&self, x: usize, y: usize) -> Color {
        if x >= self.width || y >= self.height {
            return Color::TRANSPARENT;
        }
        let i = (y * self.width + x) * 4;
        let p = &self.pixels[i..i + 4];
        Color::rgba(p[0], p[1], p[2], p[3])
    }

    pub(crate) fn resize(&mut self, width: usize, height: usize) {
        if width != self.width || height != self.height {
            self.width = width;
            self.height = height;
            self.pixels = vec![0; width * height * 4];
        }
    }

    pub(crate) fn clear(&mut self, c: Color) {
        for p in self.pixels.as_chunks_mut::<4>().0 {
            p.copy_from_slice(&[c.r, c.g, c.b, 255]);
        }
    }

    /// Source-over blend `c` with `coverage` in `0.0..=1.0`.
    #[inline]
    pub(crate) fn blend(&mut self, x: usize, y: usize, c: Color, coverage: f32) {
        let i = (y * self.width + x) * 4;
        blend_pixel(&mut self.pixels[i..i + 3], c, coverage);
    }

    /// Hand out horizontal bands of rows `y0..y1` to `shade`, which receives the
    /// first row of its band and the band's bytes. Large areas are shaded on
    /// several threads where the platform has them.
    pub(crate) fn shade_bands(
        &mut self,
        y0: usize,
        y1: usize,
        area: usize,
        shade: impl Fn(usize, &mut [u8]) + Sync,
    ) {
        let stride = self.width * 4;
        if y1 <= y0 || stride == 0 {
            return;
        }
        let rows = &mut self.pixels[y0 * stride..y1 * stride];
        let threads = if cfg!(target_arch = "wasm32") || area < 60_000 {
            1
        } else {
            std::thread::available_parallelism().map_or(1, |n| n.get().min(8))
        };
        if threads == 1 {
            shade(y0, rows);
            return;
        }
        let band = (y1 - y0).div_ceil(threads);
        std::thread::scope(|scope| {
            for (i, chunk) in rows.chunks_mut(band * stride).enumerate() {
                let shade = &shade;
                scope.spawn(move || shade(y0 + i * band, chunk));
            }
        });
    }

    #[inline]
    pub(crate) fn rgb(&self, x: usize, y: usize) -> [u8; 3] {
        let i = (y * self.width + x) * 4;
        [self.pixels[i], self.pixels[i + 1], self.pixels[i + 2]]
    }
}

/// Source-over blend onto the first three bytes of `p`.
#[inline]
pub(crate) fn blend_pixel(p: &mut [u8], c: Color, coverage: f32) {
    let a = (c.a as f32 * coverage + 0.5) as u32;
    if a == 0 {
        return;
    }
    if a >= 255 {
        p[..3].copy_from_slice(&[c.r, c.g, c.b]);
        return;
    }
    let ia = 255 - a;
    p[0] = ((c.r as u32 * a + p[0] as u32 * ia + 127) / 255) as u8;
    p[1] = ((c.g as u32 * a + p[1] as u32 * ia + 127) / 255) as u8;
    p[2] = ((c.b as u32 * a + p[2] as u32 * ia + 127) / 255) as u8;
}
