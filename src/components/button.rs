//! Smooth buttons: they lift on hover, squish on press and ripple from the pointer.

use super::display::spinner_shapes;
use crate::anim::{ease, SpringKind};
use crate::color::Color;
use crate::geom::{vec2, Rect, Vec2};
use crate::render::{ellipsize, measure, GlassStyle, Icon, Paint, Shape, Weight};
use crate::ui::{Align, Id, Response, Ui};

/// Visual treatment of a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Solid accent. The main action on a screen.
    #[default]
    Primary,
    Secondary,
    Outline,
    Ghost,
    Danger,
    /// Solid, with a band of light that sweeps across on hover.
    Shine,
    /// Liquid glass. Best over colorful content.
    Glass,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ButtonSize {
    /// `(height, font size, side padding)`.
    fn metrics(self) -> (f32, f32, f32) {
        match self {
            ButtonSize::Small => (32.0, 12.5, 13.0),
            ButtonSize::Medium => (40.0, 14.0, 18.0),
            ButtonSize::Large => (50.0, 15.5, 25.0),
        }
    }
}

/// A button builder.
///
/// ```no_run
/// # use peak_rust::prelude::*;
/// # fn ui(ui: &mut Ui) {
/// if Button::new("Deploy").shine().icon(Icon::Bolt).pill().show(ui).clicked {
///     // ...
/// }
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the button"]
pub struct Button<'t> {
    text: &'t str,
    style: ButtonStyle,
    size: ButtonSize,
    icon: Option<Icon>,
    trailing: Option<Icon>,
    pill: bool,
    loading: bool,
    enabled: bool,
    full_width: bool,
}

impl<'t> Button<'t> {
    pub fn new(text: &'t str) -> Button<'t> {
        Button {
            text,
            style: ButtonStyle::Primary,
            size: ButtonSize::Medium,
            icon: None,
            trailing: None,
            pill: false,
            loading: false,
            enabled: true,
            full_width: false,
        }
    }

    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    pub fn secondary(self) -> Self {
        self.style(ButtonStyle::Secondary)
    }

    pub fn outline(self) -> Self {
        self.style(ButtonStyle::Outline)
    }

    pub fn ghost(self) -> Self {
        self.style(ButtonStyle::Ghost)
    }

    pub fn danger(self) -> Self {
        self.style(ButtonStyle::Danger)
    }

    pub fn shine(self) -> Self {
        self.style(ButtonStyle::Shine)
    }

    pub fn glass(self) -> Self {
        self.style(ButtonStyle::Glass)
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn small(self) -> Self {
        self.size(ButtonSize::Small)
    }

    pub fn large(self) -> Self {
        self.size(ButtonSize::Large)
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn trailing_icon(mut self, icon: Icon) -> Self {
        self.trailing = Some(icon);
        self
    }

    pub fn pill(mut self) -> Self {
        self.pill = true;
        self
    }

    /// Show a spinner and ignore clicks.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.id();
        let (height, font, padding) = self.size.metrics();
        let icon_side = font + 3.0;
        let leading = self.loading || self.icon.is_some();
        let mut label = measure(self.text, font, Weight::Semibold);
        let mut content = label;
        if leading {
            content += icon_side + 8.0;
        }
        if self.trailing.is_some() {
            content += icon_side + 8.0;
        }
        let room = ui.available_width();
        let width = if self.full_width {
            room
        } else {
            (content + padding * 2.0).ceil().min(room.max(height))
        };
        // Shorten the label rather than spill over the edges.
        let icons = content - label;
        let text = ellipsize(self.text, font, Weight::Semibold, width - icons - padding);
        label = measure(&text, font, Weight::Semibold);
        content = icons + label;
        let rect = ui.allocate(vec2(width, height));
        let radius = if self.pill {
            height * 0.5
        } else if self.size == ButtonSize::Small {
            ui.theme().radius - 3.0
        } else {
            ui.theme().radius
        };
        let motion = Motion::run(ui, id, rect, self.enabled && !self.loading);
        let body = motion.body;
        let fg = paint_body(ui, &motion, self.style, radius, self.enabled);

        let mut x = body.center().x - content * 0.5;
        let icon_rect =
            |x: f32| Rect::new(x, body.center().y - icon_side * 0.5, icon_side, icon_side);
        if self.loading {
            for s in spinner_shapes(icon_rect(x), fg, ui.time()) {
                ui.push(s);
            }
            ui.request_animation();
        } else if let Some(icon) = self.icon {
            ui.icon(icon, icon_rect(x), fg);
        }
        if leading {
            x += icon_side + 8.0;
        }
        ui.text_in(
            Rect::new(x, body.y, label, body.h),
            &text,
            font,
            Weight::Semibold,
            fg,
            Align::Left,
        );
        if let Some(icon) = self.trailing {
            // The trailing arrow leans forward while hovered.
            ui.icon(icon, icon_rect(x + label + 8.0 + motion.hover * 2.5), fg);
        }
        motion.finish(ui, radius, fg);
        motion.response
    }
}

/// A square or round button holding only an icon.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the button"]
pub struct IconButton {
    icon: Icon,
    style: ButtonStyle,
    side: f32,
    round: bool,
}

impl IconButton {
    pub fn new(icon: Icon) -> IconButton {
        IconButton {
            icon,
            style: ButtonStyle::Secondary,
            side: 40.0,
            round: true,
        }
    }

    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    pub fn size(mut self, side: f32) -> Self {
        self.side = side;
        self
    }

    pub fn square(mut self) -> Self {
        self.round = false;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.id();
        let rect = ui.allocate(vec2(self.side, self.side));
        self.paint(ui, id, rect)
    }

    /// Draw at an explicit position.
    pub(crate) fn paint(self, ui: &mut Ui<'_>, id: Id, rect: Rect) -> Response {
        let radius = if self.round {
            rect.w * 0.5
        } else {
            ui.theme().radius
        };
        let motion = Motion::run(ui, id, rect, true);
        let fg = paint_body(ui, &motion, self.style, radius, true);
        let side = rect.w * 0.48;
        ui.icon(
            self.icon,
            Rect::from_center(motion.body.center(), side, side),
            fg,
        );
        motion.finish(ui, radius, fg);
        motion.response
    }
}

/// Shared hover and press physics.
struct Motion {
    id: Id,
    response: Response,
    body: Rect,
    hover: f32,
    press: f32,
}

impl Motion {
    fn run(ui: &mut Ui<'_>, id: Id, rect: Rect, active: bool) -> Motion {
        let response = if active {
            ui.interact(id, rect)
        } else {
            Response {
                id,
                rect,
                hovered: false,
                held: false,
                clicked: false,
                focused: false,
                changed: false,
            }
        };
        let hover = ui.animate(
            id,
            0,
            if response.hovered { 1.0 } else { 0.0 },
            SpringKind::Smooth,
        );
        let held = if response.held && response.hovered {
            1.0
        } else {
            0.0
        };
        let press = ui.animate(id, 1, held, SpringKind::Bouncy);

        if active && ((ui.input().pressed && response.hovered) || response.clicked) {
            let point = ui.input().pointer.unwrap_or(rect.center());
            let now = ui.time();
            let state = ui.state(id);
            if !state.flag || now - state.t > 0.1 {
                state.a = point.x - rect.x;
                state.b = point.y - rect.y;
                state.t = now;
                state.flag = true;
            }
        } else {
            ui.state(id);
        }
        if response.clicked {
            // Quick taps never reach full press, so push the spring.
            ui.kick(id, 1, 7.0);
        }

        let squeeze = press * (rect.w * 0.035).min(5.0);
        let lift = hover * (1.0 - press.clamp(0.0, 1.0)) * 1.5;
        let body = Rect::from_center(
            rect.center() - vec2(0.0, lift),
            rect.w - squeeze * 2.0 + press.min(0.0) * -2.0,
            rect.h - squeeze.min(2.0) * 1.4,
        );
        Motion {
            id,
            response,
            body,
            hover,
            press,
        }
    }

    /// Ripple and focus ring, drawn on top of the content.
    fn finish(&self, ui: &mut Ui<'_>, radius: f32, ink: Color) {
        const RIPPLE_SECONDS: f32 = 0.55;
        let now = ui.time();
        let state = *ui.state(self.id);
        let age = (now - state.t) / RIPPLE_SECONDS;
        if state.flag && age < 1.0 && !ui.theme().reduce_motion {
            ui.request_animation();
            let origin = vec2(
                self.response.rect.x + state.a,
                self.response.rect.y + state.b,
            );
            let reach = self.body.w.max(self.body.h) * 1.1;
            let r = 6.0 + reach * ease::out_cubic(age);
            let alpha = 0.18 * (1.0 - age.max(0.0));
            let body = self.body;
            ui.clip(body, radius, |ui| {
                ui.fill(
                    Rect::from_center(origin, r * 2.0, r * 2.0),
                    r,
                    ink.alpha(alpha),
                );
            });
        } else if state.flag {
            ui.state(self.id).flag = false;
        }
        if ui.focus_ring_visible(self.id) {
            let color = ui.theme().accent;
            ui.stroke(self.body.expand(3.0), radius + 3.0, 2.0, color);
        }
    }
}

/// Paint the background of a button and return the foreground color.
fn paint_body(
    ui: &mut Ui<'_>,
    motion: &Motion,
    style: ButtonStyle,
    radius: f32,
    enabled: bool,
) -> Color {
    let theme = ui.theme().clone();
    let body = motion.body;
    let hover = motion.hover.clamp(0.0, 1.0);
    let press = motion.press.clamp(0.0, 1.0);
    let dim = if enabled { 1.0 } else { 0.38 };
    // Solid fills ease towards the background and lift off it on hover.
    let solid = |ui: &mut Ui<'_>| {
        if enabled && hover > 0.01 {
            let strength = if theme.dark { 0.5 } else { 0.20 };
            ui.shadow(
                body,
                radius,
                6.0 * hover * (1.0 - press),
                14.0 * hover,
                Color::BLACK.alpha(strength * hover),
            );
        }
        let fill = theme
            .accent
            .mix(theme.bg, hover * 0.13 + press * 0.13)
            .fade(dim);
        ui.fill(body, radius, fill);
    };

    match style {
        ButtonStyle::Primary => {
            solid(ui);
            theme.on_accent.fade(dim)
        }
        ButtonStyle::Shine => {
            solid(ui);
            // One pass of light travels across while the pointer arrives.
            let sweep = ui.animate(
                motion.id,
                2,
                if motion.response.hovered { 1.0 } else { 0.0 },
                SpringKind::Gentle,
            );
            if motion.response.hovered && sweep < 0.995 {
                let at = sweep * 1.8 - 0.4;
                let clear = theme.on_accent.alpha(0.0);
                ui.fill(
                    body,
                    radius,
                    Paint::Linear {
                        from: Vec2 {
                            x: at - 0.2,
                            y: 0.0,
                        },
                        to: Vec2 {
                            x: at + 0.2,
                            y: 0.35,
                        },
                        colors: [clear, theme.on_accent.alpha(0.28), clear],
                    },
                );
            }
            theme.on_accent.fade(dim)
        }
        ButtonStyle::Secondary => {
            let fill = theme
                .surface_alt
                .mix(theme.surface_hover, hover)
                .darken(press * 0.08)
                .fade(dim);
            ui.fill(body, radius, fill);
            ui.stroke(body, radius, 1.0, theme.border.fade(dim));
            theme.text.fade(dim)
        }
        ButtonStyle::Outline => {
            ui.fill(body, radius, theme.text.alpha(hover * 0.07 + press * 0.06));
            let edge = theme.text.alpha(0.28).mix(theme.text, hover);
            ui.stroke(body, radius, 1.2, edge.fade(dim));
            theme.text.fade(dim)
        }
        ButtonStyle::Ghost => {
            ui.fill(body, radius, theme.text.alpha(hover * 0.09 + press * 0.05));
            theme.text_dim.mix(theme.text, hover).fade(dim)
        }
        // A heavy outline that fills in as you aim at it.
        ButtonStyle::Danger => {
            ui.fill(body, radius, theme.danger.fade(hover * dim));
            ui.stroke(body, radius, 2.0, theme.danger.fade(dim));
            theme.danger.mix(theme.bg, hover).fade(dim)
        }
        ButtonStyle::Glass => {
            let tint = if theme.dark {
                Color::WHITE.alpha(0.05 + hover * 0.08 + press * 0.05)
            } else {
                Color::WHITE.alpha(0.45 + hover * 0.25)
            };
            ui.push(Shape::Glass {
                blobs: vec![(body, radius)],
                merge: 0.0,
                style: GlassStyle {
                    blur: 5.0,
                    refraction: 12.0 + hover * 4.0,
                    bezel: 14.0,
                    shadow: if theme.dark { 0.30 } else { 0.14 },
                    ..GlassStyle::liquid().tint(tint)
                },
            });
            if !theme.dark {
                ui.stroke(body, radius, 1.0, theme.border);
            }
            theme.text.fade(dim)
        }
    }
}
