//! Ways to pick a value: radio buttons and a stepper.

use std::ops::RangeInclusive;

use super::controls::inert;
use crate::anim::SpringKind;
use crate::geom::{vec2, Rect};
use crate::input::Key;
use crate::render::{measure, Icon, Weight};
use crate::ui::{Align, Response, Ui};

/// One choice out of a few, listed vertically. Up and down arrows move it.
#[derive(Debug)]
#[must_use = "call `show` to draw the group"]
pub struct RadioGroup<'v> {
    selected: &'v mut usize,
    options: &'v [&'v str],
}

impl<'v> RadioGroup<'v> {
    pub fn new(selected: &'v mut usize, options: &'v [&'v str]) -> RadioGroup<'v> {
        RadioGroup { selected, options }
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Response {
        let group = ui.id();
        let theme = ui.theme().clone();
        let mut out = inert(group, Rect::default());
        let mut items = Vec::with_capacity(self.options.len());
        for (i, option) in self.options.iter().enumerate() {
            let label_w = measure(option, theme.font_size, Weight::Regular);
            let rect = ui.allocate(vec2((32.0 + label_w).ceil(), 28.0));
            let item = ui.keyed((group, i), |ui| {
                let id = ui.id();
                let item = ui.interact(id, rect);
                let on = *self.selected == i;
                let t = ui
                    .animate(id, 0, f32::from(u8::from(on)), SpringKind::Bouncy)
                    .clamp(0.0, 1.2);
                let ring = Rect::new(rect.x, rect.center().y - 10.0, 20.0, 20.0);
                let edge = theme.text_faint.mix(theme.accent, t);
                ui.fill(ring, 10.0, theme.surface_alt);
                ui.stroke(ring, 10.0, 1.5, edge);
                if t > 0.02 {
                    let dot = Rect::from_center(ring.center(), 10.0 * t, 10.0 * t);
                    ui.fill(dot, 5.0 * t, theme.accent);
                }
                if ui.focus_ring_visible(id) {
                    ui.stroke(ring.expand(3.0), 13.0, 2.0, theme.accent);
                }
                ui.text_in(
                    Rect::new(rect.x + 32.0, rect.y, label_w, rect.h),
                    option,
                    theme.font_size,
                    Weight::Regular,
                    theme.text,
                    Align::Left,
                );
                item
            });
            if item.clicked && *self.selected != i {
                *self.selected = i;
                out.changed = true;
            }
            out.rect = if i == 0 { rect } else { out.rect.union(rect) };
            items.push(item.id);
        }

        if let Some(at) = items.iter().position(|&id| ui.has_focus(id)) {
            let next = if ui.input().key(Key::Up) {
                at.saturating_sub(1)
            } else if ui.input().key(Key::Down) {
                (at + 1).min(items.len() - 1)
            } else {
                at
            };
            if next != at {
                ui.focus(items[next]);
                out.changed |= *self.selected != next;
                *self.selected = next;
                ui.request_animation();
            }
        }
        out
    }
}

/// A whole number with minus and plus buttons. Arrow keys work too.
#[derive(Debug)]
#[must_use = "call `show` to draw the stepper"]
pub struct Stepper<'v> {
    value: &'v mut i64,
    range: RangeInclusive<i64>,
}

impl<'v> Stepper<'v> {
    pub fn new(value: &'v mut i64, range: RangeInclusive<i64>) -> Stepper<'v> {
        Stepper { value, range }
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Response {
        const SIDE: f32 = 36.0;
        let group = ui.id();
        let theme = ui.theme().clone();
        let rect = ui.allocate(vec2(132.0, SIDE));
        let (lo, hi) = (*self.range.start(), *self.range.end());
        let hi = hi.max(lo);
        *self.value = (*self.value).clamp(lo, hi);
        let before = *self.value;

        ui.fill(rect, theme.radius, theme.surface_alt);
        ui.stroke(rect, theme.radius, 1.0, theme.border);
        let mut focused = false;
        for (step, icon) in [(-1, None), (1, Some(Icon::Plus))] {
            let x = if step < 0 {
                rect.x
            } else {
                rect.right() - SIDE
            };
            let hit = Rect::new(x, rect.y, SIDE, SIDE);
            let allowed = if step < 0 {
                *self.value > lo
            } else {
                *self.value < hi
            };
            ui.keyed((group, step), |ui| {
                let id = ui.id();
                let button = if allowed {
                    ui.interact(id, hit)
                } else {
                    inert(id, hit)
                };
                focused |= ui.has_focus(id);
                if button.clicked {
                    *self.value = self.value.saturating_add(step);
                }
                if button.hovered || button.held {
                    ui.fill(hit.shrink(3.0), theme.radius - 3.0, theme.surface_hover);
                }
                let ink = theme.text.fade(if allowed { 1.0 } else { 0.3 });
                match icon {
                    Some(icon) => ui.icon(icon, hit.shrink(9.0), ink),
                    None => {
                        let bar = Rect::from_center(hit.center(), 12.0, 1.8);
                        ui.fill(bar, 0.9, ink);
                    }
                }
                if ui.focus_ring_visible(id) {
                    ui.stroke(hit.shrink(1.0), theme.radius, 2.0, theme.accent);
                }
            });
        }
        if focused {
            if ui.input().key(Key::Up) || ui.input().key(Key::Right) {
                *self.value = self.value.saturating_add(1);
            }
            if ui.input().key(Key::Down) || ui.input().key(Key::Left) {
                *self.value = self.value.saturating_sub(1);
            }
        }
        *self.value = (*self.value).clamp(lo, hi);
        ui.text_in(
            rect,
            &self.value.to_string(),
            15.0,
            Weight::Semibold,
            theme.text,
            Align::Center,
        );
        let mut out = inert(group, rect);
        out.changed = *self.value != before;
        if out.changed {
            ui.request_animation();
        }
        out
    }
}
