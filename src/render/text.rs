//! Text measuring and drawing with the bundled Inter font.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

use fontdue::{Font, FontSettings, Metrics};

use super::raster::{ClipStack, Shader};
use super::{Canvas, Paint};
use crate::geom::{Rect, Vec2};

/// Bundled font weights.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Weight {
    #[default]
    Regular,
    Medium,
    Semibold,
}

fn font(weight: Weight) -> &'static Font {
    static FONTS: OnceLock<[Font; 3]> = OnceLock::new();
    let fonts = FONTS.get_or_init(|| {
        let load = |bytes: &[u8]| {
            Font::from_bytes(bytes, FontSettings::default()).expect("bundled font is valid")
        };
        [
            load(include_bytes!("../../assets/fonts/Inter-Regular.otf")),
            load(include_bytes!("../../assets/fonts/Inter-Medium.otf")),
            load(include_bytes!("../../assets/fonts/Inter-SemiBold.otf")),
        ]
    });
    &fonts[weight as usize]
}

/// Width of a single line of text in logical pixels.
pub fn measure(text: &str, size: f32, weight: Weight) -> f32 {
    let f = font(weight);
    text.chars().map(|c| f.metrics(c, size).advance_width).sum()
}

/// Comfortable line height for a font size.
pub fn line_height(size: f32) -> f32 {
    (size * 1.45).round()
}

/// Greedy word wrap returning `(start, end)` character indices of every line.
/// All characters are covered, so carets can be mapped onto lines.
pub fn wrap_ranges(text: &str, size: f32, weight: Weight, max_width: f32) -> Vec<(usize, usize)> {
    let f = font(weight);
    let chars: Vec<char> = text.chars().collect();
    let mut lines = Vec::new();
    let mut start = 0;
    let mut width = 0.0;
    let mut last_break = None;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            lines.push((start, i));
            start = i + 1;
            width = 0.0;
            last_break = None;
            i += 1;
            continue;
        }
        let advance = f.metrics(c, size).advance_width;
        // Trailing spaces may hang past the edge instead of starting a line.
        if width + advance > max_width && i > start && c != ' ' {
            let cut = last_break.unwrap_or(i);
            lines.push((start, cut));
            start = cut;
            width = chars[start..i]
                .iter()
                .map(|&c| f.metrics(c, size).advance_width)
                .sum();
            last_break = None;
            continue;
        }
        width += advance;
        if c == ' ' {
            last_break = Some(i + 1);
        }
        i += 1;
    }
    lines.push((start, chars.len()));
    lines
}

/// Word wrap `text` into lines no wider than `max_width`.
pub fn wrap(text: &str, size: f32, weight: Weight, max_width: f32) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    wrap_ranges(text, size, weight, max_width)
        .into_iter()
        .map(|(a, b)| {
            chars[a..b]
                .iter()
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

/// Shorten `text` with an ellipsis so it fits within `max_width`.
pub fn ellipsize(text: &str, size: f32, weight: Weight, max_width: f32) -> Cow<'_, str> {
    if measure(text, size, weight) <= max_width {
        return Cow::Borrowed(text);
    }
    let f = font(weight);
    let mut width = f.metrics('\u{2026}', size).advance_width;
    if width > max_width {
        return Cow::Borrowed("");
    }
    let mut end = 0;
    for (i, c) in text.char_indices() {
        width += f.metrics(c, size).advance_width;
        if width > max_width {
            break;
        }
        end = i + c.len_utf8();
    }
    Cow::Owned(format!("{}\u{2026}", text[..end].trim_end()))
}

/// Rasterized glyphs, keyed by weight, glyph index and size in quarter pixels.
#[derive(Default)]
pub(crate) struct GlyphCache {
    glyphs: HashMap<(Weight, u16, u32), (Metrics, Vec<u8>)>,
}

impl GlyphCache {
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        canvas: &mut Canvas,
        clips: &ClipStack,
        pos: Vec2,
        text: &str,
        size: f32,
        weight: Weight,
        paint: &Paint,
        bounds: Rect,
        scale: f32,
    ) {
        // Keep memory flat when an app animates through many sizes.
        if self.glyphs.len() > 2048 {
            self.glyphs.clear();
        }
        let f = font(weight);
        let quarter = (size * scale * 4.0).round() as u32;
        let px = quarter as f32 / 4.0;
        let shader = Shader::new(paint, bounds, scale);
        let clip = clips.bounds(f32::MIN, f32::MIN, f32::MAX, f32::MAX);
        let baseline = (pos.y * scale).round() as i64;
        let mut pen = pos.x * scale;
        for ch in text.chars() {
            let index = f.lookup_glyph_index(ch);
            let (m, bitmap) = self
                .glyphs
                .entry((weight, index, quarter))
                .or_insert_with(|| f.rasterize_indexed(index, px));
            let gx = pen.round() as i64 + m.xmin as i64;
            let gy = baseline - m.height as i64 - m.ymin as i64;
            pen += m.advance_width;
            for row in 0..m.height {
                let y = gy + row as i64;
                if y < clip.y0 as i64 || y >= clip.y1 as i64 {
                    continue;
                }
                for col in 0..m.width {
                    let x = gx + col as i64;
                    let a = bitmap[row * m.width + col];
                    if a == 0 || x < clip.x0 as i64 || x >= clip.x1 as i64 {
                        continue;
                    }
                    let (x, y) = (x as usize, y as usize);
                    let cov = a as f32 / 255.0 * clips.coverage(x as f32 + 0.5, y as f32 + 0.5);
                    canvas.blend(x, y, shader.at(x, y), cov);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_on_words_and_newlines() {
        let lines = wrap("the quick brown fox\njumps", 14.0, Weight::Regular, 70.0);
        assert!(lines.len() >= 3);
        assert_eq!(lines.last().unwrap(), "jumps");
        for l in &lines {
            assert!(measure(l, 14.0, Weight::Regular) <= 70.0, "{l:?}");
        }
    }

    #[test]
    fn ellipsis_fits_the_width() {
        let short = ellipsize("hi", 14.0, Weight::Regular, 100.0);
        assert_eq!(short, "hi");
        let long = ellipsize("a very long label indeed", 14.0, Weight::Regular, 60.0);
        assert!(long.ends_with('\u{2026}'));
        assert!(measure(&long, 14.0, Weight::Regular) <= 60.0);
        assert_eq!(ellipsize("abc", 14.0, Weight::Regular, 1.0), "");
    }

    #[test]
    fn long_words_are_split() {
        let lines = wrap(&"x".repeat(80), 14.0, Weight::Regular, 60.0);
        assert!(lines.len() > 1);
        assert_eq!(lines.concat().len(), 80);
    }
}
