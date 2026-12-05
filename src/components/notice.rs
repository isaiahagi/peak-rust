//! Messages that sit in the page: alerts and keycaps.

use crate::geom::{vec2, Rect};
use crate::render::{ellipsize, measure, wrap, Icon, Weight};
use crate::theme::Tone;
use crate::ui::{Align, Ui};

/// A boxed message with a title. Unlike a toast it stays until you stop
/// drawing it.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the alert"]
pub struct Alert<'t> {
    title: &'t str,
    message: &'t str,
    tone: Tone,
}

impl<'t> Alert<'t> {
    pub fn new(title: &'t str, message: &'t str) -> Alert<'t> {
        Alert {
            title,
            message,
            tone: Tone::Neutral,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        let theme = ui.theme().clone();
        let width = ui.available_width();
        let text_w = (width - 60.0).max(40.0);
        let lines = wrap(self.message, 13.0, Weight::Regular, text_w);
        let rect = ui.allocate(vec2(width, 48.0 + lines.len() as f32 * 19.0));
        let (ink, dim) = if self.tone == Tone::Accent {
            ui.fill(rect, theme.radius, theme.accent);
            (theme.on_accent, theme.on_accent.fade(0.75))
        } else {
            ui.fill(rect, theme.radius, theme.surface_alt);
            let (width, edge) = if self.tone == Tone::Danger {
                (1.8, theme.danger)
            } else {
                (1.0, theme.border)
            };
            ui.stroke(rect, theme.radius, width, edge);
            (theme.text, theme.text_dim)
        };
        let icon = match self.tone {
            Tone::Success => Icon::Check,
            Tone::Danger => Icon::Close,
            Tone::Neutral | Tone::Accent | Tone::Warning => Icon::Bell,
        };
        ui.icon(
            icon,
            Rect::new(rect.x + 16.0, rect.y + 14.0, 20.0, 20.0),
            ink,
        );
        ui.text_in(
            Rect::new(rect.x + 46.0, rect.y + 14.0, text_w, 20.0),
            &ellipsize(self.title, 14.0, Weight::Semibold, text_w),
            14.0,
            Weight::Semibold,
            ink,
            Align::Left,
        );
        for (i, line) in lines.iter().enumerate() {
            let y = rect.y + 36.0 + i as f32 * 19.0;
            ui.text_in(
                Rect::new(rect.x + 46.0, y, text_w, 19.0),
                line,
                13.0,
                Weight::Regular,
                dim,
                Align::Left,
            );
        }
        rect
    }
}

/// A keyboard key, for showing shortcuts.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the key"]
pub struct Kbd<'t> {
    key: &'t str,
}

impl<'t> Kbd<'t> {
    pub fn new(key: &'t str) -> Kbd<'t> {
        Kbd { key }
    }

    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        let theme = ui.theme().clone();
        let width = (measure(self.key, 12.0, Weight::Medium) + 16.0)
            .max(26.0)
            .ceil();
        let rect = ui.allocate(vec2(width, 26.0));
        // The darker slab underneath gives the cap its depth.
        ui.fill(rect, 7.0, theme.surface_hover);
        let face = Rect::new(rect.x + 1.0, rect.y + 1.0, rect.w - 2.0, rect.h - 4.0);
        ui.fill(face, 6.0, theme.surface_alt);
        ui.stroke(rect, 7.0, 1.0, theme.border);
        ui.text_in(
            face,
            self.key,
            12.0,
            Weight::Medium,
            theme.text,
            Align::Center,
        );
        rect
    }
}
