//! The display list and the software renderer that turns it into pixels.
//!
//! Components never touch pixels. They push [`Shape`]s in logical coordinates and
//! the [`Renderer`] rasterizes the list into an RGBA [`Canvas`]. If a frame produces
//! the same list as the previous one, nothing is redrawn at all.

mod canvas;
mod glass;
mod icon;
mod raster;
mod text;

pub use canvas::Canvas;
pub(crate) use icon::arc as arc_points;
pub use icon::Icon;
pub use text::{ellipsize, line_height, measure, wrap, wrap_ranges, Weight};

use crate::color::Color;
use crate::geom::{Rect, Vec2};

/// How a shape is colored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    Solid(Color),
    /// Three stop gradient from `from` to `to`, both in `0..1` coordinates of the
    /// painted rectangle. Colors are clamped outside that segment.
    Linear {
        from: Vec2,
        to: Vec2,
        colors: [Color; 3],
    },
    /// Gradient sweeping around the center, starting at `angle` radians.
    Conic {
        angle: f32,
        colors: [Color; 4],
    },
}

impl Paint {
    /// Left to right gradient.
    pub fn horizontal(a: Color, b: Color, c: Color) -> Paint {
        Paint::Linear {
            from: Vec2 { x: 0.0, y: 0.0 },
            to: Vec2 { x: 1.0, y: 0.0 },
            colors: [a, b, c],
        }
    }

    /// Top to bottom gradient.
    pub fn vertical(a: Color, b: Color) -> Paint {
        Paint::Linear {
            from: Vec2 { x: 0.0, y: 0.0 },
            to: Vec2 { x: 0.0, y: 1.0 },
            colors: [a, a.mix(b, 0.5), b],
        }
    }

    /// Top left to bottom right gradient.
    pub fn diagonal(a: Color, b: Color, c: Color) -> Paint {
        Paint::Linear {
            from: Vec2 { x: 0.0, y: 0.0 },
            to: Vec2 { x: 1.0, y: 1.0 },
            colors: [a, b, c],
        }
    }
}

impl From<Color> for Paint {
    fn from(c: Color) -> Paint {
        Paint::Solid(c)
    }
}

/// Parameters of the liquid glass material.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassStyle {
    /// Frosting radius in logical pixels. `0.0` is perfectly clear.
    pub blur: f32,
    /// Color laid over the glass. Its alpha sets the strength.
    pub tint: Color,
    /// How far the rim bends the background, in logical pixels.
    pub refraction: f32,
    /// Width of the curved rim.
    pub bezel: f32,
    /// `1.0` keeps colors, higher values make them richer.
    pub saturation: f32,
    /// Strength of the specular rim light, `0.0..=1.0`.
    pub highlight: f32,
    /// Direction the light comes from, in radians.
    pub light: f32,
    /// Color fringing at the rim, `0.0..=1.0`.
    pub dispersion: f32,
    /// Opacity of the drop shadow under the glass, `0.0` for none.
    pub shadow: f32,
}

impl GlassStyle {
    /// The default liquid glass: lightly frosted with a strong rim.
    pub fn liquid() -> GlassStyle {
        GlassStyle {
            blur: 6.0,
            tint: Color::rgba(255, 255, 255, 20),
            refraction: 22.0,
            bezel: 20.0,
            saturation: 1.45,
            highlight: 0.75,
            light: -2.2,
            dispersion: 0.0,
            shadow: 0.30,
        }
    }

    /// Almost transparent, for lenses and droplets.
    pub fn clear() -> GlassStyle {
        GlassStyle {
            blur: 1.0,
            tint: Color::rgba(255, 255, 255, 10),
            refraction: 28.0,
            bezel: 24.0,
            ..GlassStyle::liquid()
        }
    }

    /// Heavily blurred panel for text content.
    pub fn frosted() -> GlassStyle {
        GlassStyle {
            blur: 24.0,
            tint: Color::rgba(255, 255, 255, 26),
            refraction: 12.0,
            bezel: 16.0,
            saturation: 1.6,
            highlight: 0.55,
            ..GlassStyle::liquid()
        }
    }

    /// Same material with a dark tint, readable over bright content.
    pub fn smoked() -> GlassStyle {
        GlassStyle {
            tint: Color::rgba(8, 8, 8, 130),
            ..GlassStyle::frosted()
        }
    }

    pub fn tint(mut self, tint: Color) -> GlassStyle {
        self.tint = tint;
        self
    }

    pub fn blur(mut self, radius: f32) -> GlassStyle {
        self.blur = radius.max(0.0);
        self
    }

    /// How far the rim bends the background, and how wide the rim is.
    pub fn refraction(mut self, distance: f32, bezel: f32) -> GlassStyle {
        self.refraction = distance.max(0.0);
        self.bezel = bezel.max(0.0);
        self
    }

    pub fn highlight(mut self, strength: f32) -> GlassStyle {
        self.highlight = strength.clamp(0.0, 1.0);
        self
    }

    pub fn shadow(mut self, opacity: f32) -> GlassStyle {
        self.shadow = opacity.clamp(0.0, 1.0);
        self
    }
}

impl Default for GlassStyle {
    fn default() -> GlassStyle {
        GlassStyle::liquid()
    }
}

/// One drawing command.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// Filled rounded rectangle.
    Rect {
        rect: Rect,
        radius: f32,
        paint: Paint,
    },
    /// Outline drawn inside the edge of a rounded rectangle.
    Stroke {
        rect: Rect,
        radius: f32,
        width: f32,
        paint: Paint,
    },
    /// Soft shadow or glow outside a rounded rectangle.
    Shadow {
        rect: Rect,
        radius: f32,
        offset: Vec2,
        blur: f32,
        paint: Paint,
    },
    /// Liquid glass. Several blobs closer than `merge` melt into one body.
    Glass {
        blobs: Vec<(Rect, f32)>,
        merge: f32,
        style: GlassStyle,
    },
    /// A single line of text. `pos` is the left end of the baseline and
    /// gradients are mapped onto `bounds`.
    Text {
        pos: Vec2,
        text: String,
        size: f32,
        weight: Weight,
        paint: Paint,
        bounds: Rect,
    },
    /// Round capped poly lines.
    Path {
        lines: Vec<Vec<Vec2>>,
        width: f32,
        color: Color,
    },
    /// Filled polygon (even-odd).
    Polygon {
        points: Vec<Vec2>,
        paint: Paint,
    },
    /// Restrict following shapes to a rounded rectangle.
    PushClip {
        rect: Rect,
        radius: f32,
    },
    PopClip,
}

/// Rasterizes shapes into an owned canvas and caches glyphs between frames.
#[derive(Default)]
pub struct Renderer {
    canvas: Canvas,
    glyphs: text::GlyphCache,
}

impl std::fmt::Debug for Renderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Renderer")
            .field("width", &self.canvas.width())
            .field("height", &self.canvas.height())
            .finish()
    }
}

impl Renderer {
    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    /// Draw `shapes` (logical coordinates) at `scale` device pixels per logical pixel.
    pub fn render(
        &mut self,
        shapes: &[Shape],
        width: usize,
        height: usize,
        scale: f32,
        clear: Color,
    ) {
        self.canvas.resize(width, height);
        self.canvas.clear(clear);
        let mut clips = raster::ClipStack::new(width, height);
        for shape in shapes {
            let c = &mut self.canvas;
            match shape {
                Shape::Rect {
                    rect,
                    radius,
                    paint,
                } => raster::fill(c, &clips, *rect, *radius, paint, scale),
                Shape::Stroke {
                    rect,
                    radius,
                    width,
                    paint,
                } => raster::stroke(c, &clips, *rect, *radius, *width, paint, scale),
                Shape::Shadow {
                    rect,
                    radius,
                    offset,
                    blur,
                    paint,
                } => raster::shadow(c, &clips, *rect, *radius, *offset, *blur, paint, scale),
                Shape::Glass {
                    blobs,
                    merge,
                    style,
                } => glass::draw(c, &clips, blobs, *merge, style, scale),
                Shape::Text {
                    pos,
                    text,
                    size,
                    weight,
                    paint,
                    bounds,
                } => self
                    .glyphs
                    .draw(c, &clips, *pos, text, *size, *weight, paint, *bounds, scale),
                Shape::Path {
                    lines,
                    width,
                    color,
                } => raster::path(c, &clips, lines, *width, *color, scale),
                Shape::Polygon { points, paint } => {
                    raster::polygon(c, &clips, points, paint, scale)
                }
                Shape::PushClip { rect, radius } => clips.push(*rect, *radius, scale),
                Shape::PopClip => clips.pop(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_builders_set_and_bound_their_fields() {
        let style = GlassStyle::liquid()
            .blur(-1.0)
            .refraction(8.0, 12.0)
            .highlight(3.0)
            .shadow(0.5);
        assert_eq!(
            (style.blur, style.refraction, style.bezel),
            (0.0, 8.0, 12.0)
        );
        assert_eq!((style.highlight, style.shadow), (1.0, 0.5));
    }
}
