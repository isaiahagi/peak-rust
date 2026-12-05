//! Toggle, checkbox, slider and segmented control.

use std::ops::RangeInclusive;

use crate::anim::SpringKind;
use crate::color::Color;
use crate::geom::{vec2, Rect};
use crate::input::Key;
use crate::render::{ellipsize, measure, Shape, Weight};
use crate::ui::{Align, Id, Response, Ui};

fn bit(on: bool) -> f32 {
    if on {
        1.0
    } else {
        0.0
    }
}

/// The response of a widget that is not accepting input.
pub(super) fn inert(id: Id, rect: Rect) -> Response {
    Response {
        id,
        rect,
        hovered: false,
        held: false,
        clicked: false,
        focused: false,
        changed: false,
    }
}

fn focus_ring(ui: &mut Ui<'_>, id: Id, rect: Rect, radius: f32) {
    if ui.focus_ring_visible(id) {
        let color = ui.theme().accent;
        ui.stroke(rect.expand(3.0), radius + 3.0, 2.0, color);
    }
}

/// An on/off switch whose knob stretches like a droplet.
#[derive(Debug)]
#[must_use = "call `show` to draw the toggle"]
pub struct Toggle<'v> {
    value: &'v mut bool,
    label: Option<&'v str>,
    spread: bool,
    enabled: bool,
}

impl<'v> Toggle<'v> {
    pub fn new(value: &'v mut bool) -> Toggle<'v> {
        Toggle {
            value,
            label: None,
            spread: false,
            enabled: true,
        }
    }

    pub fn label(mut self, label: &'v str) -> Self {
        self.label = Some(label);
        self
    }

    /// A disabled switch is dimmed and ignores input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Fill the width: label on the left, switch on the right.
    pub fn spread(mut self) -> Self {
        self.spread = true;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Response {
        const W: f32 = 46.0;
        const H: f32 = 28.0;
        let id = ui.id();
        let theme = ui.theme().clone();
        let label_w = self
            .label
            .map_or(0.0, |l| measure(l, theme.font_size, Weight::Regular));
        let width = match (self.label, self.spread) {
            (Some(_), true) => ui.available_width(),
            (Some(_), false) => W + 10.0 + label_w,
            (None, _) => W,
        };
        let rect = ui.allocate(vec2(width.ceil(), 32.0));
        let mut response = if self.enabled {
            ui.interact(id, rect)
        } else {
            inert(id, rect)
        };
        let dim = if self.enabled { 1.0 } else { 0.4 };
        if response.clicked {
            *self.value = !*self.value;
            response.changed = true;
        }
        let on = ui.animate(id, 0, bit(*self.value), SpringKind::Bouncy);
        let held = ui.animate(id, 1, bit(response.held), SpringKind::Snappy);

        let track_x = if self.spread && self.label.is_some() {
            rect.right() - W
        } else {
            rect.x
        };
        let track = Rect::new(track_x, rect.center().y - H * 0.5, W, H);
        let t = on.clamp(0.0, 1.0);
        let off = theme.surface_hover;
        ui.fill(track, H * 0.5, off.mix(theme.accent, t).fade(dim));
        ui.stroke(track, H * 0.5, 1.0, theme.border);

        let knob_h = H - 6.0;
        let knob_w = knob_h + held.max(0.0) * 6.0;
        let travel = W - 6.0 - knob_w;
        let knob = Rect::new(track.x + 3.0 + travel * on, track.y + 3.0, knob_w, knob_h);
        ui.shadow(knob, knob_h * 0.5, 2.0, 5.0, Color::BLACK.alpha(0.25));
        let knob_color = Color::WHITE.mix(theme.on_accent, t);
        ui.fill(knob, knob_h * 0.5, knob_color.fade(dim));
        focus_ring(ui, id, track, H * 0.5);

        if let Some(label) = self.label {
            let x = if self.spread {
                rect.x
            } else {
                rect.x + W + 10.0
            };
            ui.text_in(
                Rect::new(x, rect.y, label_w, rect.h),
                label,
                theme.font_size,
                Weight::Regular,
                theme.text.fade(dim),
                Align::Left,
            );
        }
        response
    }
}

/// A checkbox whose tick draws itself.
#[derive(Debug)]
#[must_use = "call `show` to draw the checkbox"]
pub struct Checkbox<'v> {
    value: &'v mut bool,
    label: &'v str,
    enabled: bool,
}

impl<'v> Checkbox<'v> {
    pub fn new(value: &'v mut bool, label: &'v str) -> Checkbox<'v> {
        Checkbox {
            value,
            label,
            enabled: true,
        }
    }

    /// A disabled checkbox is dimmed and ignores input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.id();
        let theme = ui.theme().clone();
        let label_w = measure(self.label, theme.font_size, Weight::Regular);
        let rect = ui.allocate(vec2((22.0 + 10.0 + label_w).ceil(), 28.0));
        let mut response = if self.enabled {
            ui.interact(id, rect)
        } else {
            inert(id, rect)
        };
        let dim = if self.enabled { 1.0 } else { 0.4 };
        if response.clicked {
            *self.value = !*self.value;
            response.changed = true;
        }
        let on = ui.animate(id, 0, bit(*self.value), SpringKind::Snappy);
        let held = ui.animate(id, 1, bit(response.held), SpringKind::Snappy);
        let hover = ui.animate(id, 2, bit(response.hovered), SpringKind::Smooth);

        let boxed = Rect::new(rect.x, rect.center().y - 11.0, 22.0, 22.0).shrink(held * 1.5);
        let t = on.clamp(0.0, 1.0);
        ui.fill(boxed, 7.0, theme.surface_alt.mix(theme.accent, t).fade(dim));
        let edge = theme
            .text_faint
            .mix(theme.accent, hover.max(t).clamp(0.0, 1.0));
        ui.stroke(boxed, 7.0, 1.5, edge.fade(dim));

        if on > 0.02 {
            let p = |x: f32, y: f32| vec2(boxed.x + boxed.w * x, boxed.y + boxed.h * y);
            let (a, b, c) = (p(0.24, 0.52), p(0.43, 0.70), p(0.77, 0.33));
            // The first leg is drawn during the first third of the animation.
            let first = (t * 3.0).min(1.0);
            let second = ((t * 3.0 - 1.0) / 2.0).clamp(0.0, 1.0);
            let mut line = vec![a, a + (b - a) * first];
            if second > 0.0 {
                line.push(b + (c - b) * second);
            }
            ui.push(Shape::Path {
                lines: vec![line],
                width: 2.2,
                color: theme.on_accent.fade(dim),
            });
        }
        focus_ring(ui, id, boxed, 7.0);
        ui.text_in(
            Rect::new(rect.x + 32.0, rect.y, label_w, rect.h),
            self.label,
            theme.font_size,
            Weight::Regular,
            theme.text.fade(dim),
            Align::Left,
        );
        response
    }
}

/// A continuous value picker. Drag it or use the arrow keys.
#[derive(Debug)]
#[must_use = "call `show` to draw the slider"]
pub struct Slider<'v> {
    value: &'v mut f32,
    range: RangeInclusive<f32>,
    width: Option<f32>,
    step: Option<f32>,
}

impl<'v> Slider<'v> {
    pub fn new(value: &'v mut f32, range: RangeInclusive<f32>) -> Slider<'v> {
        Slider {
            value,
            range,
            width: None,
            step: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Snap to multiples of `step`, counted from the start of the range.
    pub fn step(mut self, step: f32) -> Self {
        self.step = (step.is_finite() && step > 0.0).then_some(step);
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Response {
        const KNOB: f32 = 20.0;
        let id = ui.id();
        let theme = ui.theme().clone();
        let width = self.width.unwrap_or_else(|| ui.available_width());
        let rect = ui.allocate(vec2(width, 28.0));
        let mut response = ui.interact(id, rect);
        let (lo, hi) = (*self.range.start(), *self.range.end());
        let span = hi - lo;
        let travel = (rect.w - KNOB).max(1.0);
        if !self.value.is_finite() {
            *self.value = lo.min(hi);
        }
        let before = *self.value;
        if response.held || (response.hovered && ui.input().pressed) {
            if let Some(p) = ui.input().pointer {
                let t = ((p.x - rect.x - KNOB * 0.5) / travel).clamp(0.0, 1.0);
                *self.value = lo + span * t;
            }
        }
        if ui.has_focus(id) {
            let step = self.step.unwrap_or(span / 20.0);
            if ui.input().key(Key::Right) || ui.input().key(Key::Up) {
                *self.value += step;
            }
            if ui.input().key(Key::Left) || ui.input().key(Key::Down) {
                *self.value -= step;
            }
            if ui.input().key(Key::Home) {
                *self.value = lo;
            }
            if ui.input().key(Key::End) {
                *self.value = hi;
            }
        }
        if let Some(step) = self.step {
            // Only touch the value once the user has changed it.
            if *self.value != before {
                *self.value = lo + ((*self.value - lo) / step).round() * step;
            }
        }
        *self.value = self.value.clamp(lo.min(hi), lo.max(hi));
        response.changed = *self.value != before;

        let target = if span == 0.0 {
            0.0
        } else {
            (*self.value - lo) / span
        };
        // Follow the pointer exactly while dragging, glide otherwise.
        let glide = ui.animate(id, 0, target, SpringKind::Snappy);
        let shown = if response.held { target } else { glide };
        let grow = ui.animate(
            id,
            1,
            bit(response.held) + bit(response.hovered) * 0.5,
            SpringKind::Bouncy,
        );

        let track = Rect::new(rect.x, rect.center().y - 3.0, rect.w, 6.0);
        ui.fill(track, 3.0, theme.surface_hover);
        let x = rect.x + travel * shown.clamp(0.0, 1.0);
        let filled = Rect::new(track.x, track.y, x - track.x + KNOB * 0.5, track.h);
        ui.fill(filled, 3.0, theme.accent);
        let side = KNOB + grow * 3.0;
        let knob = Rect::from_center(vec2(x + KNOB * 0.5, track.center().y), side, side);
        ui.shadow(knob, side * 0.5, 2.0, 7.0, Color::BLACK.alpha(0.30));
        ui.fill(knob, side * 0.5, Color::WHITE);
        ui.stroke(knob, side * 0.5, 2.0, theme.accent);
        focus_ring(ui, id, knob, side * 0.5);
        response
    }
}

/// Spring the two edges of a selection indicator with different stiffness, so it
/// stretches towards the destination and then catches up.
pub(super) fn stretchy_indicator(
    ui: &mut Ui<'_>,
    id: Id,
    index: usize,
    left: f32,
    right: f32,
) -> (f32, f32) {
    let state = ui.state(id);
    if index != state.caret {
        state.flag = index > state.caret;
        state.caret = index;
    }
    let forward = state.flag;
    let (lead, trail) = (SpringKind::Snappy, SpringKind::Gentle);
    // Springs run in offsets so scrolling the page does not wobble them.
    let l = ui.animate(id, 0, left, if forward { trail } else { lead });
    let r = ui.animate(id, 1, right, if forward { lead } else { trail });
    (l, r)
}

/// When one of `items` has focus, the left and right arrows move the selection
/// and the focus together. Returns true if the selection changed.
pub(super) fn arrow_select(ui: &mut Ui<'_>, items: &[Id], selected: &mut usize) -> bool {
    let Some(at) = items.iter().position(|&id| ui.has_focus(id)) else {
        return false;
    };
    let next = if ui.input().key(Key::Left) {
        at.saturating_sub(1)
    } else if ui.input().key(Key::Right) {
        (at + 1).min(items.len() - 1)
    } else {
        return false;
    };
    ui.focus(items[next]);
    let changed = *selected != next;
    *selected = next;
    changed
}

/// A row of options with a sliding selection.
#[derive(Debug)]
#[must_use = "call `show` to draw the control"]
pub struct Segmented<'v> {
    selected: &'v mut usize,
    options: &'v [&'v str],
    full_width: bool,
}

impl<'v> Segmented<'v> {
    pub fn new(selected: &'v mut usize, options: &'v [&'v str]) -> Segmented<'v> {
        Segmented {
            selected,
            options,
            full_width: false,
        }
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.id();
        let theme = ui.theme().clone();
        let n = self.options.len().max(1);
        let widest = self
            .options
            .iter()
            .map(|o| measure(o, 13.0, Weight::Semibold))
            .fold(0.0, f32::max);
        let natural = (widest + 28.0).ceil() * n as f32 + 8.0;
        let available = ui.available_width();
        let width = if self.full_width {
            available
        } else {
            natural.min(available)
        };
        let rect = ui.allocate(vec2(width, 38.0));
        let radius = theme.radius;
        ui.fill(rect, radius, theme.surface_alt);
        ui.stroke(rect, radius, 1.0, theme.border);

        let cell = (rect.w - 8.0) / n as f32;
        *self.selected = (*self.selected).min(n - 1);
        let mut changed = false;
        let mut last = None;
        let mut hovers = Vec::with_capacity(n);
        let mut items = Vec::with_capacity(n);
        for i in 0..self.options.len() {
            let r = Rect::new(rect.x + 4.0 + cell * i as f32, rect.y + 4.0, cell, 30.0);
            let item = ui.keyed(i, |ui| {
                let item_id = ui.id();
                ui.interact(item_id, r)
            });
            if item.clicked && *self.selected != i {
                *self.selected = i;
                changed = true;
            }
            hovers.push(item.hovered);
            items.push(item.id);
            focus_ring(ui, item.id, r, radius - 4.0);
            if item.clicked || last.is_none() {
                last = Some(item);
            }
        }

        changed |= arrow_select(ui, &items, self.selected);

        let left = cell * *self.selected as f32;
        let (l, r) = stretchy_indicator(ui, id, *self.selected, left, left + cell);
        let pill = Rect::new(rect.x + 4.0 + l, rect.y + 4.0, (r - l).max(8.0), 30.0);
        ui.shadow(pill, radius - 4.0, 2.0, 6.0, Color::BLACK.alpha(0.18));
        let lifted = if theme.dark {
            theme.surface_hover.lighten(0.07)
        } else {
            Color::WHITE
        };
        ui.fill(pill, radius - 4.0, lifted);

        for (i, option) in self.options.iter().enumerate() {
            let r = Rect::new(rect.x + 4.0 + cell * i as f32, rect.y + 4.0, cell, 30.0);
            let color = if i == *self.selected || hovers[i] {
                theme.text
            } else {
                theme.text_dim
            };
            let label = ellipsize(option, 13.0, Weight::Semibold, cell - 8.0);
            ui.text_in(r, &label, 13.0, Weight::Semibold, color, Align::Center);
        }

        let mut response = last.unwrap_or(Response {
            id,
            rect,
            hovered: false,
            held: false,
            clicked: false,
            focused: false,
            changed: false,
        });
        response.rect = rect;
        response.changed = changed;
        response
    }
}
