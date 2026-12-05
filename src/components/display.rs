//! Badges, avatars, progress, loading placeholders and toasts.

use super::unit;
use crate::anim::{ease, SpringKind};
use crate::color::Color;
use crate::geom::{vec2, Rect, Vec2};
use crate::render::{measure, GlassStyle, Icon, Paint, Shape, Weight};
use crate::theme::Tone;
use crate::ui::{Align, Ui};

/// A small pill label.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the badge"]
pub struct Badge<'t> {
    text: &'t str,
    tone: Tone,
    dot: bool,
}

impl<'t> Badge<'t> {
    pub fn new(text: &'t str) -> Badge<'t> {
        Badge {
            text,
            tone: Tone::Neutral,
            dot: false,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Add a status dot in front of the text.
    pub fn dot(mut self) -> Self {
        self.dot = true;
        self
    }

    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        let theme = ui.theme().clone();
        let lead = if self.dot { 12.0 } else { 0.0 };
        let text_w = measure(self.text, 12.0, Weight::Semibold);
        let rect = ui.allocate(vec2((text_w + 20.0 + lead).ceil(), 24.0));
        // Tones differ in weight and shape, so they read without color.
        let ink = theme.tone(self.tone);
        let fg = match self.tone {
            Tone::Accent => {
                ui.fill(rect, 12.0, theme.accent);
                theme.on_accent
            }
            Tone::Neutral => {
                ui.fill(rect, 12.0, theme.surface_alt);
                ui.stroke(rect, 12.0, 1.0, theme.border);
                theme.text_dim
            }
            Tone::Danger => {
                ui.stroke(rect, 12.0, 1.6, ink);
                ink
            }
            Tone::Success | Tone::Warning => {
                ui.stroke(rect, 12.0, 1.0, theme.text.alpha(0.28));
                ink
            }
        };
        if self.dot {
            let dot = Rect::new(rect.x + 10.0, rect.center().y - 3.0, 6.0, 6.0);
            if self.tone == Tone::Warning {
                ui.stroke(dot, 3.0, 1.4, fg);
            } else {
                ui.fill(dot, 3.0, fg);
            }
        }
        ui.text_in(
            Rect::new(rect.x + 10.0 + lead, rect.y, text_w, rect.h),
            self.text,
            12.0,
            Weight::Semibold,
            fg,
            Align::Left,
        );
        rect
    }
}

/// A round avatar with initials.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the avatar"]
pub struct Avatar<'t> {
    initials: &'t str,
    side: f32,
    online: bool,
}

impl<'t> Avatar<'t> {
    pub fn new(initials: &'t str) -> Avatar<'t> {
        Avatar {
            initials,
            side: 40.0,
            online: false,
        }
    }

    pub fn size(mut self, side: f32) -> Self {
        self.side = side;
        self
    }

    pub fn online(mut self) -> Self {
        self.online = true;
        self
    }

    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        let theme = ui.theme().clone();
        let rect = ui.allocate(vec2(self.side, self.side));
        // Initials alternate between solid and quiet, to tell neighbors apart.
        let solid = self.initials.bytes().map(u32::from).sum::<u32>() % 2 == 0;
        let fg = if solid {
            ui.fill(rect, self.side * 0.5, theme.accent);
            theme.on_accent
        } else {
            ui.fill(rect, self.side * 0.5, theme.surface_hover);
            ui.stroke(rect, self.side * 0.5, 1.0, theme.border);
            theme.text
        };
        ui.text_in(
            rect,
            self.initials,
            self.side * 0.36,
            Weight::Semibold,
            fg,
            Align::Center,
        );
        if self.online {
            let d = self.side * 0.24;
            let dot = Rect::new(rect.right() - d * 0.8, rect.bottom() - d * 0.8, d, d);
            ui.fill(dot.expand(2.5), d, theme.bg);
            ui.fill(dot, d * 0.5, theme.success);
        }
        rect
    }
}

/// A rounded progress bar. Without a value it runs indefinitely.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the bar"]
pub struct ProgressBar {
    value: Option<f32>,
    tone: Tone,
}

impl ProgressBar {
    /// `value` in `0.0..=1.0`.
    pub fn new(value: f32) -> ProgressBar {
        ProgressBar {
            value: Some(unit(value)),
            tone: Tone::Accent,
        }
    }

    pub fn indeterminate() -> ProgressBar {
        ProgressBar {
            value: None,
            tone: Tone::Accent,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        let id = ui.id();
        let theme = ui.theme().clone();
        let width = ui.available_width();
        let rect = ui.allocate(vec2(width, 8.0));
        ui.fill(rect, 4.0, theme.surface_hover);
        let paint = if self.tone == Tone::Accent {
            theme.accent
        } else {
            theme.tone(self.tone)
        };
        let fill = match self.value {
            Some(v) => {
                let shown = ui.animate(id, 0, v, SpringKind::Gentle).clamp(0.0, 1.0);
                (shown > 0.005)
                    .then(|| Rect::new(rect.x, rect.y, (rect.w * shown).max(rect.h), rect.h))
            }
            None => {
                ui.request_animation();
                let t = ease::in_out_cubic((ui.time() * 0.75).fract());
                let len = rect.w * 0.34;
                let x = rect.x - len + (rect.w + len) * t;
                Some(Rect::new(x, rect.y, len, rect.h))
            }
        };
        if let Some(fill) = fill {
            ui.clip(rect, 4.0, |ui| ui.fill(fill, 4.0, paint));
        }
        rect
    }
}

/// A circular progress ring with a percentage, handy for token budgets.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the ring"]
pub struct ProgressRing {
    value: f32,
    side: f32,
}

impl ProgressRing {
    pub fn new(value: f32) -> ProgressRing {
        ProgressRing {
            value: unit(value),
            side: 52.0,
        }
    }

    pub fn size(mut self, side: f32) -> Self {
        self.side = side;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        let id = ui.id();
        let theme = ui.theme().clone();
        let rect = ui.allocate(vec2(self.side, self.side));
        let shown = ui
            .animate(id, 0, self.value, SpringKind::Gentle)
            .clamp(0.0, 1.0);
        let width = (self.side * 0.1).max(3.0);
        let radius = self.side * 0.5 - width * 0.5;
        ui.push(Shape::Path {
            lines: vec![crate::render::arc_points(rect.center(), radius, 0.0, 1.0)],
            width,
            color: theme.surface_hover,
        });
        if shown > 0.001 {
            let color = theme.accent;
            ui.push(Shape::Path {
                lines: vec![crate::render::arc_points(
                    rect.center(),
                    radius,
                    -0.25,
                    shown,
                )],
                width,
                color,
            });
        }
        ui.text_in(
            rect,
            &format!("{:.0}%", shown * 100.0),
            self.side * 0.22,
            Weight::Semibold,
            theme.text,
            Align::Center,
        );
        rect
    }
}

/// A rotating arc whose length breathes.
pub(super) fn spinner_shapes(rect: Rect, color: Color, time: f32) -> [Shape; 1] {
    let side = rect.w.min(rect.h);
    let width = (side * 0.12).max(1.6);
    let sweep = 0.20 + 0.45 * (0.5 - 0.5 * (time * 3.0).cos());
    let start = time * 1.15 - sweep * 0.5;
    [Shape::Path {
        lines: vec![crate::render::arc_points(
            rect.center(),
            side * 0.5 - width * 0.5,
            start,
            sweep,
        )],
        width,
        color,
    }]
}

/// An indeterminate loading indicator.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the spinner"]
pub struct Spinner {
    side: f32,
}

impl Default for Spinner {
    fn default() -> Spinner {
        Spinner { side: 24.0 }
    }
}

impl Spinner {
    pub fn new() -> Spinner {
        Spinner::default()
    }

    pub fn size(mut self, side: f32) -> Self {
        self.side = side;
        self
    }

    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        ui.request_animation();
        let rect = ui.allocate(vec2(self.side, self.side));
        let color = ui.theme().accent;
        let time = ui.time();
        for s in spinner_shapes(rect, color, time) {
            ui.push(s);
        }
        rect
    }
}

/// A shimmering placeholder for content that is still loading.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the placeholder"]
pub struct Skeleton {
    width: f32,
    height: f32,
}

impl Skeleton {
    /// `width` is capped to the space available.
    pub fn new(width: f32, height: f32) -> Skeleton {
        Skeleton { width, height }
    }

    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        ui.request_animation();
        let theme = ui.theme().clone();
        let width = self.width.min(ui.available_width());
        let rect = ui.allocate(vec2(width, self.height));
        let radius = (self.height * 0.5).min(theme.radius);
        ui.fill(rect, radius, theme.surface_alt);
        let at = (ui.time() * 0.7).fract() * 2.0 - 0.5;
        let clear = theme.surface_hover.alpha(0.0);
        ui.fill(
            rect,
            radius,
            Paint::Linear {
                from: Vec2 {
                    x: at - 0.3,
                    y: 0.0,
                },
                to: Vec2 {
                    x: at + 0.3,
                    y: 0.0,
                },
                colors: [clear, theme.surface_hover.lighten(0.08), clear],
            },
        );
        rect
    }
}

#[derive(Debug)]
struct Toast {
    message: String,
    tone: Tone,
    age: f32,
    /// Keeps the identity stable while older toasts disappear.
    serial: u64,
}

/// Keep one of these in your app state, [`push`](Toasts::push) messages into it
/// and call [`show`](Toasts::show) at the end of each frame.
#[derive(Debug, Default)]
pub struct Toasts {
    items: Vec<Toast>,
    pushed: u64,
}

impl Toasts {
    const LIFETIME: f32 = 3.2;

    pub fn push(&mut self, message: impl Into<String>, tone: Tone) {
        self.pushed += 1;
        self.items.push(Toast {
            message: message.into(),
            tone,
            age: 0.0,
            serial: self.pushed,
        });
        if self.items.len() > 4 {
            self.items.remove(0);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn show(&mut self, ui: &mut Ui<'_>) {
        if self.items.is_empty() {
            return;
        }
        ui.request_animation();
        let dt = ui.dt();
        let screen = ui.screen();
        let theme = ui.theme().clone();
        let mut y = screen.y + 16.0;
        for toast in self.items.iter_mut().rev() {
            toast.age += dt;
            let enter = ease::out_cubic(toast.age / 0.28);
            let leave = ((Self::LIFETIME - toast.age) / 0.3).clamp(0.0, 1.0);
            let t = enter * leave;
            let text_w = measure(&toast.message, 13.5, Weight::Medium);
            let w = (text_w + 58.0).min(screen.w - 24.0);
            let rect = Rect::new(screen.center().x - w * 0.5, y - (1.0 - t) * 26.0, w, 44.0);
            y += 52.0;
            if t <= 0.01 {
                continue;
            }
            let hit = ui.keyed(("toast", toast.serial), |ui| {
                let id = ui.id();
                ui.overlay_sense(id, rect)
            });
            if hit.clicked {
                // Skip ahead to the fade out.
                toast.age = toast.age.max(Self::LIFETIME - 0.3);
            }
            let tint = theme.surface.alpha(0.78 * t);
            ui.push_overlay(Shape::Glass {
                blobs: vec![(rect.scaled(0.92 + 0.08 * t), 22.0)],
                merge: 0.0,
                style: GlassStyle {
                    shadow: 0.35 * t,
                    ..GlassStyle::frosted().tint(tint)
                },
            });
            let icon = match toast.tone {
                Tone::Success => Icon::Check,
                Tone::Danger => Icon::Close,
                Tone::Warning => Icon::Bell,
                Tone::Accent => Icon::Bell,
                Tone::Neutral => Icon::Bell,
            };
            let dot = Rect::new(rect.x + 10.0, rect.y + 10.0, 24.0, 24.0);
            ui.push_overlay(Shape::Rect {
                rect: dot,
                radius: 12.0,
                paint: theme.tone(toast.tone).fade(t).into(),
            });
            for s in icon.shapes(dot.shrink(5.0), theme.surface.fade(t)) {
                ui.push_overlay(s);
            }
            ui.push_overlay(Shape::Text {
                pos: vec2(rect.x + 44.0, rect.y + 27.0),
                text: toast.message.clone(),
                size: 13.5,
                weight: Weight::Medium,
                paint: theme.text.fade(t).into(),
                bounds: rect,
            });
        }
        self.items.retain(|t| t.age < Self::LIFETIME);
    }
}
