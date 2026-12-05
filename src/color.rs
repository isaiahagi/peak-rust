//! 8-bit sRGB colors with straight (not premultiplied) alpha.

/// An sRGB color with alpha.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const TRANSPARENT: Color = Color::rgba(0, 0, 0, 0);
    pub const WHITE: Color = Color::rgb(255, 255, 255);
    pub const BLACK: Color = Color::rgb(0, 0, 0);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
        Color { r, g, b, a }
    }

    /// `Color::hex(0xFF6B3D)`.
    pub const fn hex(v: u32) -> Color {
        Color::rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }

    /// Parse `RGB`, `RRGGBB` or `RRGGBBAA`, with or without a leading `#`.
    pub fn parse(text: &str) -> Option<Color> {
        let hex = text.strip_prefix('#').unwrap_or(text);
        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let digits = |from: usize, len: usize| u8::from_str_radix(&hex[from..from + len], 16).ok();
        match hex.len() {
            3 => Some(Color::rgb(
                digits(0, 1)? * 17,
                digits(1, 1)? * 17,
                digits(2, 1)? * 17,
            )),
            6 => Some(Color::rgb(digits(0, 2)?, digits(2, 2)?, digits(4, 2)?)),
            8 => Some(Color::rgba(
                digits(0, 2)?,
                digits(2, 2)?,
                digits(4, 2)?,
                digits(6, 2)?,
            )),
            _ => None,
        }
    }

    /// Replace the alpha with `a` in `0.0..=1.0`.
    pub fn alpha(self, a: f32) -> Color {
        Color {
            a: (a.clamp(0.0, 1.0) * 255.0).round() as u8,
            ..self
        }
    }

    /// Multiply the current alpha by `m`.
    pub fn fade(self, m: f32) -> Color {
        self.alpha(self.a as f32 / 255.0 * m)
    }

    /// Linear interpolation towards `o`.
    pub fn mix(self, o: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let f = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Color::rgba(
            f(self.r, o.r),
            f(self.g, o.g),
            f(self.b, o.b),
            f(self.a, o.a),
        )
    }

    pub fn lighten(self, t: f32) -> Color {
        self.mix(Color::WHITE.fade(self.a as f32 / 255.0), t)
    }

    pub fn darken(self, t: f32) -> Color {
        self.mix(Color::BLACK.fade(self.a as f32 / 255.0), t)
    }

    /// Perceived brightness in `0.0..=1.0`.
    pub fn luminance(self) -> f32 {
        (0.2126 * self.r as f32 + 0.7152 * self.g as f32 + 0.0722 * self.b as f32) / 255.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_common_hex_forms() {
        assert_eq!(Color::parse("#fff"), Some(Color::WHITE));
        assert_eq!(Color::parse("FF6A3D"), Some(Color::hex(0xFF6A3D)));
        assert_eq!(Color::parse("#00000080"), Some(Color::rgba(0, 0, 0, 128)));
        for bad in ["", "#12", "#ggg", "+1f", "#1234567", "é1"] {
            assert_eq!(Color::parse(bad), None, "{bad:?}");
        }
    }
}
