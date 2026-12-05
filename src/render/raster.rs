//! Anti-aliased rasterization based on signed distance fields.

use super::{Canvas, Paint};
use crate::color::Color;
use crate::geom::{Rect, Vec2};

/// Exponent of the corner curve. `2.0` is a circular arc, higher values give the
/// continuous ("squircle") corners that ease into the straight edges.
const SMOOTHING: f32 = 2.6;

/// A rounded rectangle in device pixels, ready for distance queries.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RoundRect {
    pub cx: f32,
    pub cy: f32,
    pub hw: f32,
    pub hh: f32,
    pub r: f32,
    n: f32,
}

impl RoundRect {
    pub fn new(rect: Rect, radius: f32, scale: f32) -> RoundRect {
        let hw = rect.w * scale * 0.5;
        let hh = rect.h * scale * 0.5;
        let max = hw.min(hh).max(0.0);
        let r = (radius * scale).clamp(0.0, max);
        // Pills and circles stay circular, everything else gets a smooth corner.
        // The corner is widened so the squircle looks as round as asked for.
        let (r, n) = if r > 0.0 && r * 1.25 < max {
            (r * 1.25, SMOOTHING)
        } else {
            (r, 2.0)
        };
        RoundRect {
            cx: (rect.x + rect.w * 0.5) * scale,
            cy: (rect.y + rect.h * 0.5) * scale,
            hw,
            hh,
            r,
            n,
        }
    }

    /// Signed distance to the edge: negative inside.
    #[inline]
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        let qx = (x - self.cx).abs() - (self.hw - self.r);
        let qy = (y - self.cy).abs() - (self.hh - self.r);
        if qx > 0.0 && qy > 0.0 {
            if self.n == 2.0 {
                (qx * qx + qy * qy).sqrt() - self.r
            } else {
                (qx.powf(self.n) + qy.powf(self.n)).powf(1.0 / self.n) - self.r
            }
        } else {
            qx.max(qy) - self.r
        }
    }

    /// Outward unit normal of the edge nearest to a point.
    #[inline]
    pub fn normal(&self, x: f32, y: f32) -> (f32, f32) {
        let (dx, dy) = (x - self.cx, y - self.cy);
        let qx = dx.abs() - (self.hw - self.r);
        let qy = dy.abs() - (self.hh - self.r);
        let (nx, ny) = if qx > 0.0 && qy > 0.0 {
            let (a, b) = if self.n == 2.0 {
                (qx, qy)
            } else {
                (qx * qx, qy * qy)
            };
            let len = (a * a + b * b).sqrt();
            (a / len, b / len)
        } else if qx > qy {
            (1.0, 0.0)
        } else {
            (0.0, 1.0)
        };
        (nx.copysign(dx), ny.copysign(dy))
    }

    /// The pixel columns of row `y` that are at least `inset` pixels inside.
    #[inline]
    pub fn solid_span(&self, y: f32, inset: f32) -> (usize, usize) {
        let dy = (y - self.cy).abs();
        if dy > self.hh - inset {
            return (0, 0);
        }
        let side = if dy > self.hh - self.r {
            self.r.max(inset)
        } else {
            inset
        };
        let a = (self.cx - self.hw + side).ceil().max(0.0) as usize;
        let b = (self.cx + self.hw - side).floor().max(0.0) as usize;
        (a, b.max(a))
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Bounds {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

impl Bounds {
    pub fn is_empty(&self) -> bool {
        self.x1 <= self.x0 || self.y1 <= self.y0
    }
}

/// Nested rounded clip regions.
pub(crate) struct ClipStack {
    width: usize,
    height: usize,
    stack: Vec<(RoundRect, Bounds)>,
}

impl ClipStack {
    pub fn new(width: usize, height: usize) -> ClipStack {
        ClipStack {
            width,
            height,
            stack: Vec::new(),
        }
    }

    fn screen(&self) -> Bounds {
        Bounds {
            x0: 0,
            y0: 0,
            x1: self.width,
            y1: self.height,
        }
    }

    pub fn push(&mut self, rect: Rect, radius: f32, scale: f32) {
        let rr = RoundRect::new(rect, radius, scale);
        let b = self.bounds(rr.cx - rr.hw, rr.cy - rr.hh, rr.cx + rr.hw, rr.cy + rr.hh);
        self.stack.push((rr, b));
    }

    pub fn pop(&mut self) {
        self.stack.pop();
    }

    /// Pixel bounds of a device space box, limited to the active clip.
    pub fn bounds(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Bounds {
        let c = self.stack.last().map_or_else(|| self.screen(), |s| s.1);
        Bounds {
            x0: (x0.floor().max(0.0) as usize).max(c.x0),
            y0: (y0.floor().max(0.0) as usize).max(c.y0),
            x1: (x1.ceil().max(0.0) as usize).min(c.x1),
            y1: (y1.ceil().max(0.0) as usize).min(c.y1),
        }
    }

    /// Anti-aliased coverage of the rounded clip corners at a pixel center.
    #[inline]
    pub fn coverage(&self, x: f32, y: f32) -> f32 {
        let mut c = 1.0;
        for (rr, _) in &self.stack {
            if rr.r > 0.0 {
                c *= (0.5 - rr.distance(x, y)).clamp(0.0, 1.0);
            }
        }
        c
    }
}

/// Evaluates a [`Paint`] over a device space box.
pub(crate) struct Shader {
    paint: Paint,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Shader {
    pub fn new(paint: &Paint, rect: Rect, scale: f32) -> Shader {
        Shader {
            paint: *paint,
            x: rect.x * scale,
            y: rect.y * scale,
            w: (rect.w * scale).max(1.0),
            h: (rect.h * scale).max(1.0),
        }
    }

    #[inline]
    pub fn at(&self, x: usize, y: usize) -> Color {
        match self.paint {
            Paint::Solid(c) => c,
            Paint::Linear { from, to, colors } => {
                let u = (x as f32 + 0.5 - self.x) / self.w;
                let v = (y as f32 + 0.5 - self.y) / self.h;
                let (dx, dy) = (to.x - from.x, to.y - from.y);
                let len = (dx * dx + dy * dy).max(1e-6);
                let t = (((u - from.x) * dx + (v - from.y) * dy) / len).clamp(0.0, 1.0);
                let c = if t < 0.5 {
                    colors[0].mix(colors[1], t * 2.0)
                } else {
                    colors[1].mix(colors[2], t * 2.0 - 1.0)
                };
                dither(c, x, y)
            }
            Paint::Conic { angle, colors } => {
                let dx = x as f32 + 0.5 - (self.x + self.w * 0.5);
                let dy = (y as f32 + 0.5 - (self.y + self.h * 0.5)) * (self.w / self.h).min(4.0);
                let turn = (dy.atan2(dx) - angle) / std::f32::consts::TAU;
                let t = turn.rem_euclid(1.0) * 4.0;
                let i = (t as usize).min(3);
                colors[i].mix(colors[(i + 1) % 4], t - i as f32)
            }
        }
    }
}

/// Ordered noise that hides gradient banding.
#[inline]
pub(crate) fn dither(c: Color, x: usize, y: usize) -> Color {
    const BAYER: [i16; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let d = i16::from(BAYER[(y & 3) * 4 + (x & 3)] > 7);
    let f = |v: u8| (v as i16 + d).min(255) as u8;
    Color::rgba(f(c.r), f(c.g), f(c.b), c.a)
}

pub(crate) fn fill(
    canvas: &mut Canvas,
    clips: &ClipStack,
    rect: Rect,
    radius: f32,
    paint: &Paint,
    scale: f32,
) {
    let rr = RoundRect::new(rect, radius, scale);
    let b = clips.bounds(rr.cx - rr.hw, rr.cy - rr.hh, rr.cx + rr.hw, rr.cy + rr.hh);
    if b.is_empty() {
        return;
    }
    let shader = Shader::new(paint, rect, scale);
    for y in b.y0..b.y1 {
        let py = y as f32 + 0.5;
        let (a, z) = rr.solid_span(py, 1.0);
        for x in b.x0..b.x1 {
            let px = x as f32 + 0.5;
            let mut cov = if x >= a && x < z {
                1.0
            } else {
                (0.5 - rr.distance(px, py)).clamp(0.0, 1.0)
            };
            if cov > 0.0 {
                cov *= clips.coverage(px, py);
                canvas.blend(x, y, shader.at(x, y), cov);
            }
        }
    }
}

pub(crate) fn stroke(
    canvas: &mut Canvas,
    clips: &ClipStack,
    rect: Rect,
    radius: f32,
    width: f32,
    paint: &Paint,
    scale: f32,
) {
    let rr = RoundRect::new(rect, radius, scale);
    let b = clips.bounds(rr.cx - rr.hw, rr.cy - rr.hh, rr.cx + rr.hw, rr.cy + rr.hh);
    if b.is_empty() {
        return;
    }
    let w = (width * scale).max(0.5);
    let shader = Shader::new(paint, rect, scale);
    for y in b.y0..b.y1 {
        let py = y as f32 + 0.5;
        let (a, z) = rr.solid_span(py, w + 1.5);
        let mut x = b.x0;
        while x < b.x1 {
            if x >= a && x < z {
                x = z;
                continue;
            }
            let px = x as f32 + 0.5;
            let d = rr.distance(px, py);
            let cov = (0.5 - d).clamp(0.0, 1.0) - (0.5 - (d + w)).clamp(0.0, 1.0);
            if cov > 0.0 {
                canvas.blend(x, y, shader.at(x, y), cov * clips.coverage(px, py));
            }
            x += 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn shadow(
    canvas: &mut Canvas,
    clips: &ClipStack,
    rect: Rect,
    radius: f32,
    offset: Vec2,
    blur: f32,
    paint: &Paint,
    scale: f32,
) {
    let body = RoundRect::new(rect, radius, scale);
    let moved = rect.translate(offset.x, offset.y);
    let cast = RoundRect::new(moved, radius, scale);
    let spread = (blur * scale).max(1.0);
    let b = clips.bounds(
        cast.cx - cast.hw - spread,
        cast.cy - cast.hh - spread,
        cast.cx + cast.hw + spread,
        cast.cy + cast.hh + spread,
    );
    if b.is_empty() {
        return;
    }
    let shader = Shader::new(paint, rect.expand(blur * 0.5), scale);
    // A point sized body is a soft spot of light and has nothing to knock out.
    let spot = body.hw < 0.5 && body.hh < 0.5;
    for y in b.y0..b.y1 {
        let py = y as f32 + 0.5;
        // Nothing is drawn underneath the body, so glass stays clear.
        let (a, z) = if spot {
            (0, 0)
        } else {
            body.solid_span(py, 1.0)
        };
        let beside = (py - body.cy).abs() > body.hh + 1.0;
        let mut x = b.x0;
        while x < b.x1 {
            if x >= a && x < z {
                x = z;
                continue;
            }
            let px = x as f32 + 0.5;
            let outside = if spot || beside || (px - body.cx).abs() > body.hw + 1.0 {
                1.0
            } else {
                (body.distance(px, py) + 0.5).clamp(0.0, 1.0)
            };
            if outside > 0.0 {
                let t = (0.5 - cast.distance(px, py) / (spread * 2.0)).clamp(0.0, 1.0);
                let falloff = t * t * (3.0 - 2.0 * t);
                if falloff > 0.0 {
                    let cov = falloff * outside * clips.coverage(px, py);
                    canvas.blend(x, y, shader.at(x, y), cov);
                }
            }
            x += 1;
        }
    }
}

fn segment_distance(px: f32, py: f32, a: Vec2, b: Vec2) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = dx * dx + dy * dy;
    let t = if len > 0.0 {
        (((px - a.x) * dx + (py - a.y) * dy) / len).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (ex, ey) = (px - a.x - dx * t, py - a.y - dy * t);
    (ex * ex + ey * ey).sqrt()
}

fn point_bounds<'a>(points: impl Iterator<Item = &'a Vec2>) -> Option<(f32, f32, f32, f32)> {
    points.fold(None, |acc, p| {
        let (x0, y0, x1, y1) = acc.unwrap_or((p.x, p.y, p.x, p.y));
        Some((x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y)))
    })
}

pub(crate) fn path(
    canvas: &mut Canvas,
    clips: &ClipStack,
    lines: &[Vec<Vec2>],
    width: f32,
    color: Color,
    scale: f32,
) {
    let half = width * scale * 0.5;
    let scaled: Vec<Vec<Vec2>> = lines
        .iter()
        .map(|l| l.iter().map(|p| *p * scale).collect())
        .collect();
    let Some((x0, y0, x1, y1)) = point_bounds(scaled.iter().flatten()) else {
        return;
    };
    let m = half + 1.0;
    let b = clips.bounds(x0 - m, y0 - m, x1 + m, y1 + m);
    if b.is_empty() {
        return;
    }
    // Coverage is gathered per segment first so overlapping joints blend once.
    let (bw, bh) = (b.x1 - b.x0, b.y1 - b.y0);
    let mut mask = vec![0.0f32; bw * bh];
    for line in &scaled {
        for s in line.windows(2) {
            let (p, q) = (s[0], s[1]);
            let sx0 = ((p.x.min(q.x) - m).max(b.x0 as f32)) as usize;
            let sy0 = ((p.y.min(q.y) - m).max(b.y0 as f32)) as usize;
            let sx1 = ((p.x.max(q.x) + m).ceil().max(0.0) as usize).min(b.x1);
            let sy1 = ((p.y.max(q.y) + m).ceil().max(0.0) as usize).min(b.y1);
            for y in sy0..sy1 {
                for x in sx0..sx1 {
                    let d = segment_distance(x as f32 + 0.5, y as f32 + 0.5, p, q);
                    let cov = (half - d + 0.5).clamp(0.0, 1.0);
                    let slot = &mut mask[(y - b.y0) * bw + (x - b.x0)];
                    *slot = slot.max(cov);
                }
            }
        }
    }
    for y in b.y0..b.y1 {
        for x in b.x0..b.x1 {
            let cov = mask[(y - b.y0) * bw + (x - b.x0)];
            if cov > 0.0 {
                let clip = clips.coverage(x as f32 + 0.5, y as f32 + 0.5);
                canvas.blend(x, y, color, cov * clip);
            }
        }
    }
}

pub(crate) fn polygon(
    canvas: &mut Canvas,
    clips: &ClipStack,
    points: &[Vec2],
    paint: &Paint,
    scale: f32,
) {
    if points.len() < 3 {
        return;
    }
    let pts: Vec<Vec2> = points.iter().map(|p| *p * scale).collect();
    let Some((x0, y0, x1, y1)) = point_bounds(pts.iter()) else {
        return;
    };
    let b = clips.bounds(x0 - 1.0, y0 - 1.0, x1 + 1.0, y1 + 1.0);
    let rect = Rect::new(x0 / scale, y0 / scale, (x1 - x0) / scale, (y1 - y0) / scale);
    let shader = Shader::new(paint, rect, scale);
    for y in b.y0..b.y1 {
        for x in b.x0..b.x1 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut inside = false;
            let mut dist = f32::MAX;
            let mut j = pts.len() - 1;
            for i in 0..pts.len() {
                let (p, q) = (pts[i], pts[j]);
                if (p.y > py) != (q.y > py) && px < (q.x - p.x) * (py - p.y) / (q.y - p.y) + p.x {
                    inside = !inside;
                }
                dist = dist.min(segment_distance(px, py, p, q));
                j = i;
            }
            let cov = (0.5 + if inside { dist } else { -dist }).clamp(0.0, 1.0);
            if cov > 0.0 {
                canvas.blend(x, y, shader.at(x, y), cov * clips.coverage(px, py));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_signs() {
        let rr = RoundRect::new(Rect::new(0.0, 0.0, 100.0, 50.0), 12.0, 1.0);
        assert!(rr.distance(50.0, 25.0) < 0.0);
        assert!(rr.distance(0.5, 0.5) > 0.0, "the corner is cut away");
        assert!(rr.distance(50.0, 60.0) > 0.0);
        assert!(rr.distance(50.0, 0.0).abs() < 1e-3);
    }

    #[test]
    fn corners_are_antialiased() {
        let mut canvas = Canvas::default();
        canvas.resize(64, 64);
        canvas.clear(Color::BLACK);
        let clips = ClipStack::new(64, 64);
        fill(
            &mut canvas,
            &clips,
            Rect::new(0.0, 0.0, 64.0, 64.0),
            32.0,
            &Color::WHITE.into(),
            1.0,
        );
        assert_eq!(canvas.get(32, 32), Color::WHITE);
        assert_eq!(canvas.get(0, 0), Color::BLACK);
        let partial = (0..64)
            .flat_map(|y| (0..64).map(move |x| (x, y)))
            .any(|(x, y)| {
                let r = canvas.get(x, y).r;
                r > 20 && r < 235
            });
        assert!(partial);
    }
}
