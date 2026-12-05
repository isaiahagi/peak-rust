//! Theme tokens and styling primitives.

use crate::color::Color;

/// Semantic color used by badges, toasts and progress.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

/// All colors and metrics the components read. Clone it, change what you like and
/// hand it to [`crate::Ui::set_theme`].
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub dark: bool,
    pub bg: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub surface_hover: Color,
    pub border: Color,
    pub text: Color,
    pub text_dim: Color,
    pub text_faint: Color,
    /// Fill of primary controls. Ink on paper, paper on ink.
    pub accent: Color,
    /// Text and icons drawn on top of `accent`.
    pub on_accent: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    /// Corner radius of controls.
    pub radius: f32,
    /// Corner radius of cards and panels.
    pub radius_lg: f32,
    pub gap: f32,
    pub control_height: f32,
    pub font_size: f32,
    /// Jump to new states instead of animating. Spinners and other progress
    /// indicators keep moving.
    pub reduce_motion: bool,
}

impl Theme {
    /// White on black. The default.
    pub fn dark() -> Theme {
        Theme {
            dark: true,
            bg: Color::hex(0x000000),
            surface: Color::hex(0x0C0C0C),
            surface_alt: Color::hex(0x151515),
            surface_hover: Color::hex(0x242424),
            border: Color::rgba(255, 255, 255, 34),
            text: Color::hex(0xFAFAFA),
            text_dim: Color::hex(0xA3A3A3),
            text_faint: Color::hex(0x6E6E6E),
            accent: Color::WHITE,
            on_accent: Color::BLACK,
            success: Color::hex(0xFAFAFA),
            warning: Color::hex(0xC4C4C4),
            danger: Color::hex(0xFAFAFA),
            radius: 12.0,
            radius_lg: 22.0,
            gap: 12.0,
            control_height: 40.0,
            font_size: 14.0,
            reduce_motion: false,
        }
    }

    /// Black on white.
    pub fn light() -> Theme {
        Theme {
            dark: false,
            bg: Color::hex(0xFFFFFF),
            surface: Color::hex(0xFFFFFF),
            surface_alt: Color::hex(0xF4F4F4),
            surface_hover: Color::hex(0xE6E6E6),
            border: Color::rgba(0, 0, 0, 34),
            text: Color::hex(0x0A0A0A),
            text_dim: Color::hex(0x545454),
            text_faint: Color::hex(0x8A8A8A),
            accent: Color::BLACK,
            on_accent: Color::WHITE,
            success: Color::hex(0x0A0A0A),
            warning: Color::hex(0x4A4A4A),
            danger: Color::hex(0x0A0A0A),
            ..Theme::dark()
        }
    }

    /// Bring your own brand color. The default themes are strictly black and white.
    pub fn with_accent(mut self, accent: Color, on_accent: Color) -> Theme {
        self.accent = accent;
        self.on_accent = on_accent;
        self
    }

    /// Turn springs, ripples and entrances off.
    pub fn with_reduced_motion(mut self) -> Theme {
        self.reduce_motion = true;
        self
    }

    pub fn with_radius(mut self, radius: f32) -> Theme {
        self.radius = radius;
        self.radius_lg = radius * 1.8;
        self
    }

    pub fn tone(&self, tone: Tone) -> Color {
        match tone {
            Tone::Neutral => self.text_dim,
            Tone::Accent => self.accent,
            Tone::Success => self.success,
            Tone::Warning => self.warning,
            Tone::Danger => self.danger,
        }
    }
}

impl Default for Theme {
    fn default() -> Theme {
        Theme::dark()
    }
}
