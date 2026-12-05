//! Liquid glass navigation: a droplet tab bar and a magnifying dock.

use super::controls::{arrow_select, stretchy_indicator};
use crate::anim::SpringKind;
use crate::color::Color;
use crate::geom::{vec2, Rect};
use crate::render::{ellipsize, measure, GlassStyle, Icon, Weight};
use crate::ui::{Align, Ui};

/// A glass tab bar whose selection flows between tabs like a drop of water.
#[derive(Debug)]
#[must_use = "call `show` to draw the tabs"]
pub struct LiquidTabs<'v> {
    selected: &'v mut usize,
    tabs: &'v [&'v str],
}

impl<'v> LiquidTabs<'v> {
    pub fn new(selected: &'v mut usize, tabs: &'v [&'v str]) -> LiquidTabs<'v> {
        LiquidTabs { selected, tabs }
    }

    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> bool {
        let id = ui.id();
        let n = self.tabs.len().max(1);
        let widest = self
            .tabs
            .iter()
            .map(|t| measure(t, 13.5, Weight::Semibold))
            .fold(0.0, f32::max);
        let width = ((widest + 34.0).ceil() * n as f32 + 12.0).min(ui.available_width());
        let rect = ui.allocate(vec2(width, 52.0));
        let theme = ui.theme().clone();
        let (veil, drop_tint) = if theme.dark {
            (Color::WHITE.alpha(0.06), Color::WHITE.alpha(0.16))
        } else {
            (Color::WHITE.alpha(0.50), Color::BLACK.alpha(0.08))
        };
        *self.selected = (*self.selected).min(n - 1);

        ui.glass(
            rect,
            26.0,
            GlassStyle {
                blur: 9.0,
                ..GlassStyle::liquid().tint(veil)
            },
        );

        let cell = (rect.w - 12.0) / n as f32;
        let mut changed = false;
        let mut held = false;
        let mut items = Vec::with_capacity(n);
        for i in 0..self.tabs.len() {
            let r = Rect::new(rect.x + 6.0 + cell * i as f32, rect.y + 6.0, cell, 40.0);
            let item = ui.keyed(i, |ui| {
                let item_id = ui.id();
                ui.interact(item_id, r)
            });
            if item.clicked && *self.selected != i {
                *self.selected = i;
                changed = true;
            }
            held |= item.held && i == *self.selected;
            items.push(item.id);
            if ui.focus_ring_visible(item.id) {
                let ring = ui.theme().text;
                ui.stroke(r, 20.0, 2.0, ring);
            }
        }

        changed |= arrow_select(ui, &items, self.selected);

        let left = cell * *self.selected as f32;
        let (l, r) = stretchy_indicator(ui, id, *self.selected, left, left + cell);
        let swell = ui.animate(id, 2, if held { 1.0 } else { 0.0 }, SpringKind::Bouncy);
        // A stretched drop gets thinner, keeping its volume.
        let stretch = ((r - l) / cell - 1.0).clamp(0.0, 1.0);
        let drop = Rect::new(
            rect.x + 6.0 + l,
            rect.y + 6.0 + stretch * 4.0,
            (r - l).max(20.0),
            40.0 - stretch * 8.0,
        )
        .expand(swell * 3.0);
        ui.glass(
            drop,
            drop.h * 0.5,
            GlassStyle {
                blur: 1.0,
                refraction: 10.0,
                bezel: 14.0,
                highlight: 0.9,
                shadow: 0.18,
                ..GlassStyle::clear().tint(drop_tint)
            },
        );

        for (i, tab) in self.tabs.iter().enumerate() {
            let r = Rect::new(rect.x + 6.0 + cell * i as f32, rect.y + 6.0, cell, 40.0);
            let color = if i == *self.selected {
                theme.text
            } else {
                theme.text.alpha(0.62)
            };
            let label = ellipsize(tab, 13.5, Weight::Semibold, cell - 10.0);
            ui.text_in(r, &label, 13.5, Weight::Semibold, color, Align::Center);
        }
        changed
    }
}

/// A glass dock of icons that grow as the pointer approaches.
#[derive(Debug)]
#[must_use = "call `show` to draw the dock"]
pub struct Dock<'v> {
    selected: &'v mut usize,
    icons: &'v [Icon],
}

impl<'v> Dock<'v> {
    pub fn new(selected: &'v mut usize, icons: &'v [Icon]) -> Dock<'v> {
        Dock { selected, icons }
    }

    /// Returns the index of the icon clicked during this frame.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Option<usize> {
        let id = ui.id();
        let theme = ui.theme().clone();
        let n = self.icons.len();
        if n == 0 {
            return None;
        }
        let available = ui.available_width();
        let slot = (52.0f32).min((available - 20.0) / n as f32);
        let rect = ui.allocate(vec2(slot * n as f32 + 20.0, 76.0));
        let bar = Rect::new(rect.x, rect.y + 10.0, rect.w, 66.0);

        ui.glass(
            bar,
            28.0,
            GlassStyle {
                blur: 10.0,
                ..GlassStyle::liquid().tint(Color::WHITE.alpha(if theme.dark {
                    0.05
                } else {
                    0.50
                }))
            },
        );

        let near = ui
            .input()
            .pointer
            .filter(|p| rect.expand(14.0).contains(*p));
        let mut clicked = None;
        for (i, &icon) in self.icons.iter().enumerate() {
            let center = vec2(rect.x + 10.0 + slot * (i as f32 + 0.5), bar.center().y);
            let target = near.map_or(0.0, |p| {
                (1.0 - (p.x - center.x).abs() / (slot * 1.8)).max(0.0)
            });
            ui.keyed((id, i), |ui| {
                let item_id = ui.id();
                let hit = Rect::from_center(center, slot, 56.0);
                let item = ui.interact(item_id, hit);
                if item.clicked {
                    *self.selected = i;
                    ui.kick(item_id, 1, 160.0);
                    clicked = Some(i);
                }
                let grow = ui.animate(item_id, 0, target, SpringKind::Snappy);
                // A click makes the icon hop.
                let hop = ui.animate(item_id, 1, 0.0, SpringKind::Bouncy);
                let side = (slot - 10.0) * (1.0 + grow * 0.28);
                let tile =
                    Rect::from_center(vec2(center.x, center.y - grow * 8.0 - hop), side, side);
                let active = i == *self.selected;
                let (fill, ink) = if active {
                    (theme.accent, theme.on_accent)
                } else {
                    (theme.text.alpha(0.08 + grow * 0.08), theme.text)
                };
                ui.fill(tile, side * 0.30, fill);
                ui.stroke(tile, side * 0.30, 1.0, theme.text.alpha(0.16));
                ui.icon(icon, tile.shrink(side * 0.25), ink);
                if active {
                    ui.fill(
                        Rect::from_center(vec2(center.x, bar.bottom() - 6.0), 5.0, 5.0),
                        2.5,
                        theme.text,
                    );
                }
                if ui.focus_ring_visible(item_id) {
                    ui.stroke(tile.expand(3.0), side * 0.34, 2.0, theme.text);
                }
            });
        }
        clicked
    }
}
