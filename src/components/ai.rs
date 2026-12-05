//! Building blocks for AI apps: prompt bar, chat bubbles, working states,
//! agent timelines, tool calls and code blocks.

use super::display::spinner_shapes;
use super::text_input::{
    byte_at, caret_for_x, caret_visible, edit, point, selection, track_focus, Rules,
};
use super::{unit, ButtonStyle, IconButton};
use crate::anim::SpringKind;
use crate::color::Color;
use crate::geom::{vec2, Rect, Vec2};
use crate::render::{
    ellipsize, line_height, measure, wrap, wrap_ranges, Icon, Paint, Shape, Weight,
};
use crate::theme::Theme;
use crate::ui::{Align, CursorIcon, Response, Ui};

/// A band of light that sweeps across text.
fn shimmer(theme: &Theme, time: f32) -> Paint {
    let at = (time * 0.55).fract() * 2.2 - 0.6;
    let base = theme.text_faint;
    Paint::Linear {
        from: Vec2 {
            x: at - 0.35,
            y: 0.0,
        },
        to: Vec2 {
            x: at + 0.35,
            y: 0.0,
        },
        colors: [base, theme.text, base],
    }
}

/// A solid dot with ripples around it: the presence of your assistant.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the orb"]
pub struct Orb {
    side: f32,
    level: f32,
    active: bool,
}

impl Orb {
    pub fn new(side: f32) -> Orb {
        Orb {
            side,
            level: 0.0,
            active: true,
        }
    }

    /// Loudness or intensity in `0.0..=1.0`. The orb swells with it.
    pub fn level(mut self, level: f32) -> Self {
        self.level = unit(level);
        self
    }

    /// A resting orb does not animate and costs no frames.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        let id = ui.id();
        let rect = ui.allocate(vec2(self.side, self.side));
        let level = ui.animate(id, 0, self.level, SpringKind::Snappy);
        self.paint(ui, rect, level);
        rect
    }

    fn paint(self, ui: &mut Ui<'_>, rect: Rect, level: f32) {
        let ink = ui.theme().accent;
        let t = if self.active {
            ui.request_animation();
            ui.time()
        } else {
            0.0
        };
        let half = rect.w * 0.5;
        let breathe = if self.active {
            (t * 2.1).sin() * 0.025
        } else {
            0.0
        };
        let core = half * (0.38 + breathe + level * 0.22);
        let circle = |r: f32| Rect::from_center(rect.center(), r * 2.0, r * 2.0);
        for i in 0..2 {
            let offset = i as f32 * 0.5;
            let phase = if self.active {
                (t * 0.55 + offset).fract()
            } else {
                offset * 0.8 + 0.2
            };
            let r = core + (half - core) * phase;
            let strength = (1.0 - phase) * (0.40 + level * 0.40);
            ui.stroke(circle(r), r, 1.2, ink.alpha(strength));
        }
        ui.fill(circle(core), core, ink);
    }
}

/// Three bouncing dots: "someone is typing".
#[derive(Clone, Copy, Debug, Default)]
#[must_use = "call `show` to draw the dots"]
pub struct TypingDots;

impl TypingDots {
    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        let rect = ui.allocate(vec2(38.0, 20.0));
        Self::paint(ui, rect);
        rect
    }

    fn paint(ui: &mut Ui<'_>, rect: Rect) {
        ui.request_animation();
        let color = ui.theme().text_dim;
        let t = ui.time();
        for i in 0..3 {
            let wave = (t * 6.0 - i as f32 * 0.9).sin().max(0.0);
            let dot = Rect::from_center(
                vec2(rect.x + 7.0 + i as f32 * 12.0, rect.center().y - wave * 4.0),
                7.0,
                7.0,
            );
            ui.fill(dot, 3.5, color.fade(0.45 + wave * 0.55));
        }
    }
}

/// `42s`, then `1m 05s` once a minute has passed.
fn elapsed_label(seconds: f32) -> String {
    let total = seconds.max(0.0) as u64;
    if total < 60 {
        format!("{total}s")
    } else {
        format!("{}m {:02}s", total / 60, total % 60)
    }
}

/// A shimmering "Thinking..." line with a pulsing spark and optional timer.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the indicator"]
pub struct Thinking<'t> {
    label: &'t str,
    seconds: Option<f32>,
}

impl<'t> Thinking<'t> {
    pub fn new(label: &'t str) -> Thinking<'t> {
        Thinking {
            label,
            seconds: None,
        }
    }

    /// Show how long the model has been working.
    pub fn elapsed(mut self, seconds: f32) -> Self {
        self.seconds = Some(seconds);
        self
    }

    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        ui.request_animation();
        let theme = ui.theme().clone();
        let t = ui.time();
        let label_w = measure(self.label, 14.0, Weight::Medium);
        let timer = self.seconds.map(elapsed_label);
        let timer_w = timer
            .as_deref()
            .map_or(0.0, |s| measure(s, 12.5, Weight::Regular) + 10.0);
        let rect = ui.allocate(vec2((28.0 + label_w + timer_w).ceil(), 24.0));
        let pulse = 8.0 + 2.5 * (t * 4.0).sin();
        ui.fill(
            Rect::from_center(vec2(rect.x + 10.0, rect.center().y), pulse, pulse),
            pulse * 0.5,
            theme.accent,
        );
        ui.text_in(
            Rect::new(rect.x + 28.0, rect.y, label_w, rect.h),
            self.label,
            14.0,
            Weight::Medium,
            shimmer(&theme, t),
            Align::Left,
        );
        if let Some(timer) = timer {
            ui.text_in(
                Rect::new(rect.x + 38.0 + label_w, rect.y, timer_w, rect.h),
                &timer,
                12.5,
                Weight::Regular,
                theme.text_faint,
                Align::Left,
            );
        }
        rect
    }
}

/// Bars that move with a voice.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the wave"]
pub struct VoiceWave {
    level: f32,
    bars: usize,
}

impl VoiceWave {
    /// `level` is the current loudness in `0.0..=1.0`.
    pub fn new(level: f32) -> VoiceWave {
        VoiceWave {
            level: unit(level),
            bars: 24,
        }
    }

    pub fn bars(mut self, bars: usize) -> Self {
        self.bars = bars.max(1);
        self
    }

    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        ui.request_animation();
        let theme = ui.theme().clone();
        let width = (self.bars as f32 * 7.0).min(ui.available_width());
        let rect = ui.allocate(vec2(width, 36.0));
        let t = ui.time();
        let bars = (width / 7.0) as usize;
        for i in 0..bars {
            let u = i as f32 / bars.max(2) as f32;
            let envelope = (u * std::f32::consts::PI).sin();
            let wobble = 0.5 + 0.5 * (t * 7.0 + i as f32 * 0.8).sin() * (t * 3.1 + u * 9.0).cos();
            let h = 4.0 + 30.0 * self.level * envelope * wobble;
            let bar = Rect::new(rect.x + i as f32 * 7.0, rect.center().y - h * 0.5, 4.0, h);
            ui.fill(bar, 2.0, theme.accent.fade(0.45 + 0.55 * envelope));
        }
        rect
    }
}

/// One message in a conversation.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the bubble"]
pub struct ChatBubble<'t> {
    text: &'t str,
    user: bool,
    visible: Option<usize>,
    typing: bool,
}

impl<'t> ChatBubble<'t> {
    /// A message from the person, aligned right.
    pub fn user(text: &'t str) -> ChatBubble<'t> {
        ChatBubble {
            text,
            user: true,
            visible: None,
            typing: false,
        }
    }

    /// A reply from the model, aligned left with an orb.
    pub fn assistant(text: &'t str) -> ChatBubble<'t> {
        ChatBubble {
            user: false,
            ..ChatBubble::user(text)
        }
    }

    /// Reveal only the first `chars` characters with a streaming cursor.
    pub fn streaming(mut self, chars: usize) -> Self {
        self.visible = Some(chars);
        self
    }

    /// Show typing dots instead of text.
    pub fn typing(mut self) -> Self {
        self.typing = true;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        const SIZE: f32 = 14.0;
        let id = ui.id();
        let theme = ui.theme().clone();
        let t = ui.appear(id);
        let full = ui.available_width();
        let avatar = if self.user { 0.0 } else { 38.0 };
        let max_text = ((full - avatar) * 0.82 - 30.0).max(40.0);

        let total = self.text.chars().count();
        let shown = self.visible.map_or(total, |v| v.min(total));
        let streaming = shown < total;
        let text = &self.text[..byte_at(self.text, shown)];
        let lines = wrap(text, SIZE, Weight::Regular, max_text);
        let lh = line_height(SIZE) + 1.0;

        // Size from the whole message so the bubble does not jitter while streaming.
        let widest = wrap(self.text, SIZE, Weight::Regular, max_text)
            .iter()
            .map(|l| measure(l, SIZE, Weight::Regular))
            .fold(0.0, f32::max);
        let (w, h) = if self.typing {
            (68.0, 40.0)
        } else {
            (
                (widest + 30.0 + if streaming { 10.0 } else { 0.0 }).ceil(),
                lh * lines.len() as f32 + 20.0,
            )
        };
        let rect = ui.allocate(vec2(full, h));
        let x = if self.user {
            rect.right() - w
        } else {
            rect.x + avatar
        };
        let bubble = Rect::new(x, rect.y + (1.0 - t) * 10.0, w, h);
        let radius = 18.0;
        let fg = if self.user {
            ui.fill(bubble, radius, theme.accent.fade(t));
            theme.on_accent.fade(t)
        } else {
            ui.fill(bubble, radius, theme.surface_alt.fade(t));
            ui.stroke(bubble, radius, 1.0, theme.border.fade(t));
            let orb = Rect::new(rect.x, bubble.y + 5.0, 30.0, 30.0);
            Orb::new(30.0)
                .active(streaming || self.typing)
                .paint(ui, orb, 0.1);
            theme.text.fade(t)
        };

        if self.typing {
            TypingDots::paint(ui, Rect::new(bubble.x + 15.0, bubble.y + 10.0, 38.0, 20.0));
            return rect;
        }
        let mut end = vec2(bubble.x + 15.0, bubble.y + 10.0);
        for (i, line) in lines.iter().enumerate() {
            let r = Rect::new(bubble.x + 15.0, bubble.y + 10.0 + lh * i as f32, w, lh);
            ui.text_in(r, line, SIZE, Weight::Regular, fg, Align::Left);
            end = vec2(r.x + measure(line, SIZE, Weight::Regular), r.y);
        }
        if streaming {
            ui.request_animation();
            let pulse = 0.55 + 0.45 * (ui.time() * 9.0).sin();
            ui.fill(
                Rect::new(end.x + 3.0, end.y + lh * 0.5 - 4.0, 8.0, 8.0),
                4.0,
                theme.accent.fade(pulse),
            );
        }
        rect
    }
}

/// What the person did with the prompt bar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PromptResponse {
    /// The message that was sent. The bar has already been cleared.
    pub submitted: Option<String>,
    pub stop: bool,
    pub attach: bool,
    pub mic: bool,
}

/// A chat input with a rotating glow, growing text area and send/stop button.
/// Enter sends, Shift+Enter adds a line.
#[derive(Debug)]
#[must_use = "call `show` to draw the prompt bar"]
pub struct PromptBar<'v> {
    text: &'v mut String,
    placeholder: &'v str,
    model: Option<&'v str>,
    busy: bool,
}

impl<'v> PromptBar<'v> {
    pub fn new(text: &'v mut String) -> PromptBar<'v> {
        PromptBar {
            text,
            placeholder: "Ask anything",
            model: None,
            busy: false,
        }
    }

    pub fn placeholder(mut self, placeholder: &'v str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Name shown in the chip next to the attach button.
    pub fn model(mut self, model: &'v str) -> Self {
        self.model = Some(model);
        self
    }

    /// While busy the send button turns into stop and the glow keeps moving.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> PromptResponse {
        const SIZE: f32 = 15.0;
        const LINE: f32 = 22.0;
        const MAX_LINES: usize = 5;
        let id = ui.id();
        let theme = ui.theme().clone();
        let width = ui.available_width();
        let inner_w = (width - 36.0).max(20.0);
        let mut out = PromptResponse::default();

        // Edit first so this frame already has the new size.
        track_focus(ui, id, self.text);
        if ui.has_focus(id) {
            let rules = Rules {
                multiline: true,
                ..Rules::default()
            };
            let result = edit(ui, id, self.text, rules);
            if result.submitted && !self.busy && !self.text.trim().is_empty() {
                out.submitted = Some(std::mem::take(self.text).trim().to_string());
                let state = ui.state(id);
                state.caret = 0;
                state.anchor = None;
            }
        }

        let ranges = wrap_ranges(self.text, SIZE, Weight::Regular, inner_w);
        let visible = ranges.len().clamp(1, MAX_LINES);
        let target_h = LINE * visible as f32 + 76.0;
        let height = ui.animate(id, 3, target_h, SpringKind::Snappy);
        let rect = ui.allocate(vec2(width, height.round()));
        let text_area = Rect::new(rect.x + 18.0, rect.y + 16.0, inner_w, LINE * visible as f32);

        // The text area takes focus; the buttons below handle their own clicks.
        let hit = Rect::new(rect.x, rect.y, rect.w, rect.h - 52.0);
        let dragging = ui.is_active(id) && !ui.input().pressed;
        let area = ui.interact(id, hit);
        if area.hovered {
            ui.set_cursor(CursorIcon::Text);
        }
        let focused = ui.has_focus(id);
        let focus = ui.animate(id, 0, f32::from(u8::from(focused)), SpringKind::Smooth);
        let energy = ui.animate(id, 1, f32::from(u8::from(self.busy)), SpringKind::Smooth);
        let radius = 26.0;
        let lift = if theme.dark { 0.45 } else { 0.08 };
        ui.shadow(rect, radius, 8.0, 24.0, Color::BLACK.alpha(lift));
        ui.fill(rect, radius, theme.surface);
        ui.stroke(rect, radius, 1.0, theme.border);
        if focus > 0.01 {
            ui.stroke(rect, radius, 1.4, theme.text.alpha(0.55 * focus.min(1.0)));
        }
        if energy > 0.01 {
            // While the model works, a highlight travels around the edge.
            ui.request_animation();
            let ink = theme.text.fade(energy.min(1.0));
            let clear = ink.alpha(0.0);
            let angle = ui.time() * 2.6;
            ui.stroke(
                rect,
                radius,
                2.0,
                Paint::Conic {
                    angle,
                    colors: [ink, clear, clear, clear],
                },
            );
        }

        // Keep the caret line in view when the text is taller than the bar.
        let chars = self.text.chars().count();
        let state = *ui.state(id);
        let caret = state.caret.min(chars);
        let caret_line = ranges
            .iter()
            .rposition(|&(start, _)| caret >= start)
            .unwrap_or(0);
        let first = caret_line.saturating_sub(visible - 1);
        let slice = |a: usize, b: usize| &self.text[byte_at(self.text, a)..byte_at(self.text, b)];

        let pressed = ui.input().pressed && area.hovered;
        if pressed || dragging {
            if let Some(p) = ui.input().pointer {
                let line =
                    (((p.y - text_area.y) / LINE).max(0.0) as usize + first).min(ranges.len() - 1);
                let (a, b) = ranges[line];
                let at = a + caret_for_x(slice(a, b), p.x - text_area.x, SIZE);
                point(ui, id, self.text, at, pressed, false);
            }
        }

        if self.text.is_empty() {
            ui.text_in(
                Rect::new(text_area.x, text_area.y, inner_w, LINE),
                self.placeholder,
                SIZE,
                Weight::Regular,
                theme.text_faint,
                Align::Left,
            );
        }
        for (row, &(a, b)) in ranges.iter().skip(first).take(visible).enumerate() {
            let r = Rect::new(text_area.x, text_area.y + LINE * row as f32, inner_w, LINE);
            let line = slice(a, b);
            if let Some((from, to)) = selection(state.anchor, caret).filter(|_| focused) {
                let (from, to) = (from.max(a), to.min(b));
                if from < to {
                    let x = r.x + measure(slice(a, from), SIZE, Weight::Regular);
                    let w = measure(slice(from, to), SIZE, Weight::Regular);
                    ui.fill(
                        Rect::new(x, r.y + 1.0, w, 20.0),
                        4.0,
                        theme.text.alpha(0.22),
                    );
                }
            }
            ui.text_in(r, line, SIZE, Weight::Regular, theme.text, Align::Left);
        }
        if focused && caret_visible(ui, id) {
            let (a, _) = ranges[caret_line];
            let x = text_area.x + measure(slice(a, caret.max(a)), SIZE, Weight::Regular);
            let y = text_area.y + LINE * (caret_line - first) as f32 + 2.0;
            ui.fill(Rect::new(x, y, 1.6, 18.0), 0.8, theme.accent);
        }

        // Bottom toolbar.
        let y = rect.bottom() - 48.0;
        let attach_id = ui.id();
        let attach = IconButton::new(Icon::Plus)
            .style(ButtonStyle::Secondary)
            .paint(ui, attach_id, Rect::new(rect.x + 12.0, y, 36.0, 36.0));
        out.attach = attach.clicked;
        if let Some(model) = self.model {
            let w = measure(model, 12.5, Weight::Medium) + 36.0;
            let chip = Rect::new(rect.x + 56.0, y + 3.0, w, 30.0);
            if chip.right() < rect.right() - 100.0 {
                ui.stroke(chip, 15.0, 1.0, theme.border);
                ui.fill(
                    Rect::new(chip.x + 13.0, chip.y + 12.0, 6.0, 6.0),
                    3.0,
                    theme.text,
                );
                ui.text_in(
                    Rect::new(chip.x + 26.0, chip.y, w, chip.h),
                    model,
                    12.5,
                    Weight::Medium,
                    theme.text_dim,
                    Align::Left,
                );
            }
        }
        let mic_id = ui.id();
        let mic = IconButton::new(Icon::Mic).style(ButtonStyle::Ghost).paint(
            ui,
            mic_id,
            Rect::new(rect.right() - 92.0, y, 36.0, 36.0),
        );
        out.mic = mic.clicked;

        let send_id = ui.id();
        let send_rect = Rect::new(rect.right() - 48.0, y, 36.0, 36.0);
        let ready = self.busy || !self.text.trim().is_empty();
        let style = if ready {
            ButtonStyle::Primary
        } else {
            ButtonStyle::Secondary
        };
        let icon = if self.busy { Icon::Stop } else { Icon::ArrowUp };
        let send = IconButton::new(icon)
            .style(style)
            .paint(ui, send_id, send_rect);
        if send.clicked {
            if self.busy {
                out.stop = true;
            } else if ready {
                out.submitted = Some(std::mem::take(self.text).trim().to_string());
                let state = ui.state(id);
                state.caret = 0;
                state.anchor = None;
            }
        }
        // Clicking a toolbar button keeps the keyboard in the text area.
        if attach.clicked || mic.clicked || send.clicked {
            ui.focus(id);
        }
        out
    }
}

/// A row of prompt ideas.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the chips"]
pub struct Suggestions<'t> {
    items: &'t [&'t str],
}

impl<'t> Suggestions<'t> {
    pub fn new(items: &'t [&'t str]) -> Suggestions<'t> {
        Suggestions { items }
    }

    /// Returns the index of the chip that was clicked.
    pub fn show(self, ui: &mut Ui<'_>) -> Option<usize> {
        let mut picked = None;
        ui.wrap(|ui| {
            for (i, item) in self.items.iter().enumerate() {
                ui.keyed(i, |ui| {
                    let clicked = super::Button::new(item)
                        .secondary()
                        .small()
                        .pill()
                        .show(ui)
                        .clicked;
                    if clicked {
                        picked = Some(i);
                    }
                });
            }
        });
        picked
    }
}

/// Progress of a step or tool call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Pending,
    Running,
    Done,
    Failed,
}

fn status_badge(ui: &mut Ui<'_>, rect: Rect, status: Status) {
    let theme = ui.theme().clone();
    let r = rect.w * 0.5;
    match status {
        Status::Pending => {
            ui.stroke(rect.shrink(2.0), r, 1.6, theme.text_faint.fade(0.7));
        }
        Status::Running => {
            ui.request_animation();
            let time = ui.time();
            for s in spinner_shapes(rect.shrink(1.0), theme.accent, time) {
                ui.push(s);
            }
        }
        Status::Done | Status::Failed => {
            if status == Status::Done {
                ui.fill(rect, r, theme.success);
                ui.icon(Icon::Check, rect.shrink(rect.w * 0.18), theme.bg);
            } else {
                ui.stroke(rect, r, 1.6, theme.danger);
                ui.icon(Icon::Close, rect.shrink(rect.w * 0.2), theme.danger);
            }
        }
    }
}

/// One entry of [`AgentSteps`].
#[derive(Clone, Copy, Debug)]
pub struct AgentStep<'t> {
    pub title: &'t str,
    pub detail: &'t str,
    pub status: Status,
}

impl<'t> AgentStep<'t> {
    pub fn new(title: &'t str, detail: &'t str, status: Status) -> AgentStep<'t> {
        AgentStep {
            title,
            detail,
            status,
        }
    }
}

/// A timeline showing what an agent has done and is doing.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the timeline"]
pub struct AgentSteps<'t> {
    steps: &'t [AgentStep<'t>],
}

impl<'t> AgentSteps<'t> {
    pub fn new(steps: &'t [AgentStep<'t>]) -> AgentSteps<'t> {
        AgentSteps { steps }
    }

    pub fn show(self, ui: &mut Ui<'_>) -> Rect {
        const ROW: f32 = 46.0;
        let theme = ui.theme().clone();
        let width = ui.available_width();
        let rect = ui.allocate(vec2(width, ROW * self.steps.len() as f32));
        for (i, step) in self.steps.iter().enumerate() {
            let y = rect.y + ROW * i as f32;
            if i + 1 < self.steps.len() {
                let color = if step.status == Status::Done {
                    theme.success.alpha(0.45)
                } else {
                    theme.border
                };
                ui.fill(
                    Rect::new(rect.x + 9.0, y + 26.0, 2.0, ROW - 24.0),
                    1.0,
                    color,
                );
            }
            status_badge(ui, Rect::new(rect.x, y + 2.0, 20.0, 20.0), step.status);
            let paint = match step.status {
                Status::Running => shimmer(&theme, ui.time()),
                Status::Pending => theme.text_faint.into(),
                _ => theme.text.into(),
            };
            ui.clip(Rect::new(rect.x + 30.0, y, rect.w - 30.0, ROW), 0.0, |ui| {
                ui.text_in(
                    Rect::new(rect.x + 32.0, y + 2.0, rect.w - 32.0, 20.0),
                    &ellipsize(step.title, 14.0, Weight::Medium, rect.w - 32.0),
                    14.0,
                    Weight::Medium,
                    paint,
                    Align::Left,
                );
                ui.text_in(
                    Rect::new(rect.x + 32.0, y + 22.0, rect.w - 32.0, 18.0),
                    &ellipsize(step.detail, 12.0, Weight::Regular, rect.w - 32.0),
                    12.0,
                    Weight::Regular,
                    theme.text_faint,
                    Align::Left,
                );
            });
        }
        rect
    }
}

/// A collapsible card describing one tool invocation.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the card"]
pub struct ToolCall<'t> {
    name: &'t str,
    summary: &'t str,
    output: &'t str,
    status: Status,
}

impl<'t> ToolCall<'t> {
    pub fn new(name: &'t str, summary: &'t str) -> ToolCall<'t> {
        ToolCall {
            name,
            summary,
            output: "",
            status: Status::Done,
        }
    }

    pub fn status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }

    /// Text revealed when the card is open.
    pub fn output(mut self, output: &'t str) -> Self {
        self.output = output;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>, open: &mut bool) -> Response {
        const HEADER: f32 = 48.0;
        let id = ui.id();
        let theme = ui.theme().clone();
        let width = ui.available_width();
        let lines = wrap(self.output, 12.5, Weight::Regular, width - 32.0);
        let body_h = lines.len() as f32 * 19.0 + 18.0;
        let t = ui
            .animate(id, 0, f32::from(u8::from(*open)), SpringKind::Snappy)
            .max(0.0);
        let rect = ui.allocate(vec2(width, HEADER + body_h * t));
        let header = Rect::new(rect.x, rect.y, rect.w, HEADER);
        let mut response = ui.interact(id, header);
        if response.clicked {
            *open = !*open;
            response.changed = true;
        }
        let hover = ui.animate(
            id,
            1,
            f32::from(u8::from(response.hovered)),
            SpringKind::Smooth,
        );
        let radius = theme.radius + 2.0;
        ui.fill(
            rect,
            radius,
            theme.surface_alt.mix(theme.surface_hover, hover * 0.5),
        );
        ui.stroke(rect, radius, 1.0, theme.border);

        let mid = header.center().y;
        let tile = Rect::new(rect.x + 10.0, mid - 14.0, 28.0, 28.0);
        ui.fill(tile, 8.0, theme.text.alpha(0.09));
        ui.icon(Icon::Terminal, tile.shrink(6.0), theme.text);
        let name = ellipsize(self.name, 13.5, Weight::Semibold, rect.w - 120.0);
        let name_w = measure(&name, 13.5, Weight::Semibold);
        ui.text_in(
            Rect::new(rect.x + 48.0, header.y, name_w, HEADER),
            &name,
            13.5,
            Weight::Semibold,
            theme.text,
            Align::Left,
        );
        let summary_x = rect.x + 58.0 + name_w;
        let room = Rect::new(
            summary_x,
            header.y,
            (rect.right() - 66.0 - summary_x).max(0.0),
            HEADER,
        );
        ui.text_in(
            room,
            &ellipsize(self.summary, 12.5, Weight::Regular, room.w),
            12.5,
            Weight::Regular,
            theme.text_faint,
            Align::Left,
        );
        status_badge(
            ui,
            Rect::new(rect.right() - 58.0, mid - 9.0, 18.0, 18.0),
            self.status,
        );
        let chevron = if *open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        ui.icon(
            chevron,
            Rect::new(rect.right() - 32.0, mid - 9.0, 18.0, 18.0),
            theme.text_dim,
        );
        if ui.focus_ring_visible(id) {
            ui.stroke(rect.expand(3.0), radius + 3.0, 2.0, theme.accent);
        }
        if t > 0.01 {
            let body = Rect::new(rect.x, header.bottom(), rect.w, rect.h - HEADER);
            ui.clip(body, 0.0, |ui| {
                ui.fill(
                    Rect::new(body.x + 12.0, body.y, body.w - 24.0, 1.0),
                    0.0,
                    theme.border,
                );
                for (i, line) in lines.iter().enumerate() {
                    ui.text_in(
                        Rect::new(body.x + 16.0, body.y + 9.0 + i as f32 * 19.0, body.w, 19.0),
                        line,
                        12.5,
                        Weight::Regular,
                        theme.text_dim,
                        Align::Left,
                    );
                }
            });
        }
        response
    }
}

/// What a run of code is, so it can be shaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token {
    Plain,
    Keyword,
    Name,
    Literal,
    Comment,
    Punctuation,
}

/// Byte length of the string literal at the start of `code`, honoring escapes.
fn string_end(code: &str) -> usize {
    let mut escaped = false;
    for (i, c) in code.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => return i + 1,
            _ => {}
        }
    }
    code.len()
}

/// Split a line of Rust-like code into classified runs.
fn highlight(line: &str) -> Vec<(&str, Token)> {
    const KEYWORDS: [&str; 22] = [
        "as", "async", "await", "const", "else", "enum", "false", "fn", "for", "if", "impl", "in",
        "let", "match", "mod", "move", "mut", "pub", "struct", "true", "use", "while",
    ];
    let mut runs = Vec::new();
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        let (len, token) = if rest.starts_with("//") {
            (rest.len(), Token::Comment)
        } else if c == '"' {
            let end = string_end(rest);
            (end, Token::Literal)
        } else if c.is_alphabetic() || c == '_' {
            let end = rest
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            let word = &rest[..end];
            let token = if KEYWORDS.contains(&word) {
                Token::Keyword
            } else if c.is_uppercase() || rest[end..].starts_with(['(', '!']) {
                Token::Name
            } else {
                Token::Plain
            };
            (end, token)
        } else if c.is_ascii_digit() {
            let end = rest
                .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '_'))
                .unwrap_or(rest.len());
            (end, Token::Literal)
        } else if c == ' ' {
            let end = rest.find(|c| c != ' ').unwrap_or(rest.len());
            (end, Token::Plain)
        } else {
            (c.len_utf8(), Token::Punctuation)
        };
        runs.push((&rest[..len], token));
        rest = &rest[len..];
    }
    runs
}

/// A code panel with tonal syntax highlighting and a copy button.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the block"]
pub struct CodeBlock<'t> {
    language: &'t str,
    code: &'t str,
}

impl<'t> CodeBlock<'t> {
    pub fn new(language: &'t str, code: &'t str) -> CodeBlock<'t> {
        CodeBlock { language, code }
    }

    /// `clicked` reports the copy button. The code is also handed to the
    /// platform clipboard.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Response {
        const SIZE: f32 = 12.5;
        let id = ui.id();
        let theme = ui.theme().clone();
        let width = ui.available_width();
        let lines: Vec<&str> = self.code.lines().collect();
        let rect = ui.allocate(vec2(width, lines.len() as f32 * 20.0 + 52.0));
        ui.fill(rect, 16.0, theme.surface_alt.mix(theme.bg, 0.5));
        ui.stroke(rect, 16.0, 1.0, theme.border);
        ui.text_in(
            Rect::new(rect.x + 16.0, rect.y + 4.0, 100.0, 32.0),
            self.language,
            11.5,
            Weight::Semibold,
            theme.text_faint,
            Align::Left,
        );
        let copy = IconButton::new(Icon::Copy)
            .style(ButtonStyle::Ghost)
            .size(28.0)
            .square();
        let at = Rect::new(rect.right() - 36.0, rect.y + 6.0, 28.0, 28.0);
        let response = copy.paint(ui, id, at);
        if response.clicked {
            ui.copy_text(self.code);
        }
        ui.clip(rect.shrink(8.0), 8.0, |ui| {
            for (i, line) in lines.iter().enumerate() {
                let y = rect.y + 40.0 + i as f32 * 20.0;
                let mut x = rect.x + 16.0;
                for (run, token) in highlight(line) {
                    // Inter's space is narrow, widen it to keep indentation clear.
                    if run.starts_with(' ') {
                        x += run.len() as f32 * SIZE * 0.5;
                        continue;
                    }
                    let (color, weight) = match token {
                        Token::Keyword => (theme.text, Weight::Semibold),
                        Token::Name => (theme.text, Weight::Medium),
                        Token::Plain => (theme.text.mix(theme.text_dim, 0.4), Weight::Regular),
                        Token::Literal => (theme.text_dim, Weight::Regular),
                        Token::Comment | Token::Punctuation => (theme.text_faint, Weight::Regular),
                    };
                    let w = measure(run, SIZE, weight);
                    ui.push(Shape::Text {
                        pos: vec2(x, y + 14.0),
                        text: run.to_string(),
                        size: SIZE,
                        weight,
                        paint: color.into(),
                        bounds: Rect::new(x, y, w, 20.0),
                    });
                    x += w;
                }
            }
        });
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_waits_are_shown_in_minutes() {
        assert_eq!(elapsed_label(59.9), "59s");
        assert_eq!(elapsed_label(65.0), "1m 05s");
        assert_eq!(elapsed_label(-3.0), "0s");
    }

    #[test]
    fn escaped_quotes_stay_inside_the_string() {
        let runs = highlight(r#""a \" b" x"#);
        assert_eq!(runs[0], (r#""a \" b""#, Token::Literal));
    }

    #[test]
    fn highlight_keeps_every_character() {
        let line = r#"let x = Button::new("hi") // 42"#;
        let joined: String = highlight(line).iter().map(|r| r.0).collect();
        assert_eq!(joined, line);
    }

    #[test]
    fn highlight_handles_unterminated_strings_and_unicode() {
        let line = "\"é héllo → ";
        let joined: String = highlight(line).iter().map(|r| r.0).collect();
        assert_eq!(joined, line);
    }
}
