//! Liquid glass: frost the backdrop, bend it at the rim, then add light.

use super::canvas::blend_pixel;
use super::raster::{ClipStack, RoundRect};
use super::{Canvas, GlassStyle};
use crate::color::Color;
use crate::geom::{Rect, Vec2};

/// A downsampled copy of part of the canvas, blurred into frost.
struct Image {
    w: usize,
    h: usize,
    px: Vec<[f32; 3]>,
}

impl Image {
    /// Average `step`x`step` blocks of `source`.
    fn downsample(source: &Region, step: usize) -> Image {
        let (w, h) = (source.w.div_ceil(step), source.h.div_ceil(step));
        let mut px = Vec::with_capacity(w * h);
        for oy in 0..h {
            for ox in 0..w {
                let mut sum = [0u32; 3];
                let mut n = 0u32;
                for y in oy * step..((oy + 1) * step).min(source.h) {
                    for x in ox * step..((ox + 1) * step).min(source.w) {
                        let p = source.px[y * source.w + x];
                        for i in 0..3 {
                            sum[i] += u32::from(p[i]);
                        }
                        n += 1;
                    }
                }
                let n = n.max(1) as f32;
                px.push([sum[0] as f32 / n, sum[1] as f32 / n, sum[2] as f32 / n]);
            }
        }
        Image { w, h, px }
    }

    /// Three passes of a sliding box filter approximate a Gaussian.
    fn blur(&mut self, radius: usize) {
        if radius == 0 {
            return;
        }
        let mut line = Vec::new();
        for _ in 0..3 {
            for y in 0..self.h {
                box_line(&mut self.px, y * self.w, 1, self.w, radius, &mut line);
            }
            for x in 0..self.w {
                box_line(&mut self.px, x, self.w, self.h, radius, &mut line);
            }
        }
    }

    /// Bilinear sample, clamped to the edges.
    #[inline]
    fn sample(&self, x: f32, y: f32) -> [f32; 3] {
        let (x0, x1, tx) = bracket(x, self.w);
        let (y0, y1, ty) = bracket(y, self.h);
        let mut out = [0.0; 3];
        for (i, o) in out.iter_mut().enumerate() {
            let a = self.px[y0 * self.w + x0][i];
            let b = self.px[y0 * self.w + x1][i];
            let c = self.px[y1 * self.w + x0][i];
            let d = self.px[y1 * self.w + x1][i];
            let u = a + (b - a) * tx;
            let v = c + (d - c) * tx;
            *o = u + (v - u) * ty;
        }
        out
    }

    /// Interpolate one whole row, so the flat interior only lerps sideways.
    fn row(&self, y: f32, out: &mut Vec<[f32; 3]>) {
        let (y0, y1, ty) = bracket(y, self.h);
        out.clear();
        out.extend((0..self.w).map(|x| {
            let a = self.px[y0 * self.w + x];
            let b = self.px[y1 * self.w + x];
            [
                a[0] + (b[0] - a[0]) * ty,
                a[1] + (b[1] - a[1]) * ty,
                a[2] + (b[2] - a[2]) * ty,
            ]
        }));
    }
}

/// The two texels around a continuous coordinate and the weight between them.
#[inline]
fn bracket(v: f32, len: usize) -> (usize, usize, f32) {
    let v = (v - 0.5).clamp(0.0, (len - 1) as f32);
    let a = v as usize;
    (a, (a + 1).min(len - 1), v - a as f32)
}

/// A sharp copy of part of the canvas.
struct Region {
    w: usize,
    h: usize,
    px: Vec<[u8; 3]>,
}

impl Region {
    fn capture(c: &Canvas, x0: usize, y0: usize, w: usize, h: usize) -> Region {
        let mut px = Vec::with_capacity(w * h);
        for y in y0..y0 + h {
            px.extend((x0..x0 + w).map(|x| c.rgb(x, y)));
        }
        Region { w, h, px }
    }

    #[inline]
    fn sample(&self, x: f32, y: f32) -> [f32; 3] {
        let (x0, x1, tx) = bracket(x, self.w);
        let (y0, y1, ty) = bracket(y, self.h);
        let mut out = [0.0; 3];
        for (i, o) in out.iter_mut().enumerate() {
            let a = f32::from(self.px[y0 * self.w + x0][i]);
            let b = f32::from(self.px[y0 * self.w + x1][i]);
            let c = f32::from(self.px[y1 * self.w + x0][i]);
            let d = f32::from(self.px[y1 * self.w + x1][i]);
            let u = a + (b - a) * tx;
            let v = c + (d - c) * tx;
            *o = u + (v - u) * ty;
        }
        out
    }
}

/// Saturation and tint of the material.
#[derive(Clone, Copy)]
struct Grade {
    saturation: f32,
    tint: [f32; 3],
    amount: f32,
}

impl Grade {
    #[inline]
    fn apply(&self, mut c: [f32; 3]) -> [f32; 3] {
        let luma = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        for (v, tint) in c.iter_mut().zip(self.tint) {
            *v = (luma + (*v - luma) * self.saturation).clamp(0.0, 255.0);
            *v += (tint - *v) * self.amount;
        }
        c
    }
}

#[inline]
fn color(c: [f32; 3]) -> Color {
    Color::rgb(
        c[0].clamp(0.0, 255.0) as u8,
        c[1].clamp(0.0, 255.0) as u8,
        c[2].clamp(0.0, 255.0) as u8,
    )
}

fn box_line(
    px: &mut [[f32; 3]],
    start: usize,
    stride: usize,
    len: usize,
    radius: usize,
    line: &mut Vec<[f32; 3]>,
) {
    line.clear();
    line.extend((0..len).map(|i| px[start + i * stride]));
    let last = len as isize - 1;
    let at = |i: isize| line[i.clamp(0, last) as usize];
    let r = radius as isize;
    let norm = 1.0 / (2 * radius + 1) as f32;
    let mut sum = [0.0f32; 3];
    for i in -r..=r {
        let p = at(i);
        for c in 0..3 {
            sum[c] += p[c];
        }
    }
    for i in 0..len as isize {
        px[start + i as usize * stride] = [sum[0] * norm, sum[1] * norm, sum[2] * norm];
        let (add, sub) = (at(i + r + 1), at(i - r));
        for c in 0..3 {
            sum[c] += add[c] - sub[c];
        }
    }
}

/// Smooth union: distances closer than `k` melt together.
#[inline]
fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

fn field(shapes: &[RoundRect], k: f32, x: f32, y: f32) -> f32 {
    let mut d = shapes[0].distance(x, y);
    for s in &shapes[1..] {
        d = smooth_min(d, s.distance(x, y), k);
    }
    d
}

pub(crate) fn draw(
    canvas: &mut Canvas,
    clips: &ClipStack,
    blobs: &[(Rect, f32)],
    merge: f32,
    style: &GlassStyle,
    scale: f32,
) {
    let Some(&(first, _)) = blobs.first() else {
        return;
    };
    let shapes: Vec<RoundRect> = blobs
        .iter()
        .map(|&(r, radius)| RoundRect::new(r, radius, scale))
        .collect();
    let area = blobs.iter().fold(first, |a, &(r, _)| a.union(r));
    let k = merge * scale;
    let grow = k * 0.25 + 1.0;
    let b = clips.bounds(
        area.x * scale - grow,
        area.y * scale - grow,
        area.right() * scale + grow,
        area.bottom() * scale + grow,
    );

    let refraction = style.refraction * scale;
    let bezel = (style.bezel * scale).max(1.0);
    let blur = style.blur * scale;
    // The source extends past the glass so the rim can look outwards. It is
    // captured before the shadow, so the rim never bends its own shadow.
    let pad = (refraction * 1.2 + blur).ceil() as usize + 2;
    let sx = b.x0.saturating_sub(pad);
    let sy = b.y0.saturating_sub(pad);
    let source = (!b.is_empty()).then(|| {
        let sw = (b.x1 + pad).min(canvas.width()) - sx;
        let sh = (b.y1 + pad).min(canvas.height()) - sy;
        Region::capture(canvas, sx, sy, sw, sh)
    });

    if style.shadow > 0.0 {
        for &(rect, radius) in blobs {
            let drop = (rect.h * 0.12).min(14.0);
            let shade = Color::BLACK.alpha(style.shadow).into();
            let offset = Vec2 { x: 0.0, y: drop };
            super::raster::shadow(
                canvas,
                clips,
                rect,
                radius,
                offset,
                drop * 2.2 + 6.0,
                &shade,
                scale,
            );
        }
    }
    let Some(sharp) = source else {
        return;
    };

    let grade = Grade {
        saturation: style.saturation,
        tint: [
            f32::from(style.tint.r),
            f32::from(style.tint.g),
            f32::from(style.tint.b),
        ],
        amount: f32::from(style.tint.a) / 255.0,
    };
    let step = ((blur / 5.0) as usize).clamp(1, 4);
    let mut frost = Image::downsample(&sharp, step);
    frost.blur((blur / step as f32 / 1.8).round() as usize);
    for p in &mut frost.px {
        *p = grade.apply(*p);
    }
    let inv = 1.0 / step as f32;

    let shading = Shading {
        shapes: &shapes,
        clips,
        k,
        frost,
        sharp,
        grade,
        inv,
        origin: (sx, sy),
        x0: b.x0,
        x1: b.x1,
        bezel,
        refraction,
        light: (style.light.cos(), style.light.sin()),
        highlight: style.highlight,
        dispersion: style.dispersion,
        rim_width: 1.6 * scale,
    };
    let width = canvas.width();
    let covered = (b.x1 - b.x0) * (b.y1 - b.y0);
    canvas.shade_bands(b.y0, b.y1, covered, |first, band| {
        let mut row = Vec::new();
        for (i, pixels) in band.chunks_exact_mut(width * 4).enumerate() {
            shading.row(first + i, pixels, &mut row);
        }
    });
}

/// Everything needed to shade one row of glass.
struct Shading<'a> {
    shapes: &'a [RoundRect],
    clips: &'a ClipStack,
    k: f32,
    frost: Image,
    sharp: Region,
    grade: Grade,
    inv: f32,
    origin: (usize, usize),
    x0: usize,
    x1: usize,
    bezel: f32,
    refraction: f32,
    light: (f32, f32),
    highlight: f32,
    dispersion: f32,
    rim_width: f32,
}

impl Shading<'_> {
    fn row(&self, y: usize, pixels: &mut [u8], row: &mut Vec<[f32; 3]>) {
        let (shapes, frost, inv) = (self.shapes, &self.frost, self.inv);
        let py = y as f32 + 0.5;
        let lpy = py - self.origin.1 as f32;
        frost.row(lpy * inv, row);
        let single = shapes.len() == 1;
        // The flat middle of a single blob needs no distance queries at all.
        let flat = if single {
            shapes[0].solid_span(py, self.bezel + 0.5)
        } else {
            (0, 0)
        };
        for x in self.x0..self.x1 {
            let px = x as f32 + 0.5;
            let lpx = px - self.origin.0 as f32;
            let interior = x >= flat.0 && x < flat.1;
            let d = if interior {
                -self.bezel
            } else {
                field(shapes, self.k, px, py)
            };
            let cov = (0.5 - d).clamp(0.0, 1.0);
            if cov <= 0.0 {
                continue;
            }
            let target = &mut pixels[x * 4..x * 4 + 3];
            let depth = (-d).max(0.0);
            let edge = (1.0 - depth / self.bezel).clamp(0.0, 1.0);
            if edge <= 0.0 {
                let (x0, x1, t) = bracket(lpx * inv, frost.w);
                let (a, b) = (row[x0], row[x1]);
                let c = [
                    a[0] + (b[0] - a[0]) * t,
                    a[1] + (b[1] - a[1]) * t,
                    a[2] + (b[2] - a[2]) * t,
                ];
                blend_pixel(target, color(c), cov * self.clips.coverage(px, py));
                continue;
            }

            // Surface normal of the curved rim.
            let (nx, ny) = if single {
                shapes[0].normal(px, py)
            } else {
                let nx = field(shapes, self.k, px + 1.0, py) - field(shapes, self.k, px - 1.0, py);
                let ny = field(shapes, self.k, px, py + 1.0) - field(shapes, self.k, px, py - 1.0);
                let len = (nx * nx + ny * ny).sqrt().max(1e-4);
                (nx / len, ny / len)
            };

            let bend = edge * edge * self.refraction;
            // The rim is thinner, so it frosts less than the middle.
            let clarity = edge * edge * 0.5;
            let look = |amount: f32| {
                let (qx, qy) = (lpx + nx * amount, lpy + ny * amount);
                let mut c = frost.sample(qx * inv, qy * inv);
                if clarity > 0.01 {
                    let s = self.grade.apply(self.sharp.sample(qx, qy));
                    for i in 0..3 {
                        c[i] += (s[i] - c[i]) * clarity;
                    }
                }
                c
            };
            let mut c = look(bend);
            let spread = self.dispersion * edge * edge;
            if spread > 0.12 {
                c[0] = look(bend * (1.0 + spread * 0.35))[0];
                c[2] = look(bend * (1.0 - spread * 0.35))[2];
            }

            // Specular light: a thin bright line plus a soft inner sheen, strongest
            // where the surface faces the light or directly away from it.
            let facing = nx * self.light.0 + ny * self.light.1;
            let (front, back) = (facing.max(0.0), (-facing).max(0.0));
            let lobe = front * front + 0.6 * back * back * back;
            let line = (1.0 - depth / self.rim_width).clamp(0.0, 1.0);
            let sheen = edge * edge * edge * 0.22;
            let light = (self.highlight * (line * (0.18 + 0.82 * lobe) + sheen * lobe)).min(1.0);
            for v in &mut c {
                *v += (255.0 - v.clamp(0.0, 255.0)) * light;
            }
            blend_pixel(target, color(c), cov * self.clips.coverage(px, py));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_keeps_flat_color() {
        let mut img = Image {
            w: 8,
            h: 8,
            px: vec![[40.0, 80.0, 120.0]; 64],
        };
        img.blur(3);
        for p in img.px {
            assert!((p[0] - 40.0).abs() < 0.01 && (p[2] - 120.0).abs() < 0.01);
        }
    }

    #[test]
    fn nearby_blobs_merge() {
        assert!(smooth_min(2.0, 2.0, 12.0) < 0.0);
        assert_eq!(smooth_min(2.0, 40.0, 12.0), 2.0);
    }
}
