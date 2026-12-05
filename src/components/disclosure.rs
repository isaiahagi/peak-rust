//! A section that opens and closes.

use crate::anim::SpringKind;
use crate::geom::{vec2, Rect};
use crate::render::{ellipsize, Icon, Weight};
use crate::ui::{Align, Response, Ui};

/// A titled section whose content slides open.
#[derive(Clone, Copy, Debug)]
#[must_use = "call `show` to draw the section"]
pub struct Accordion<'t> {
    title: &'t str,
}

impl<'t> Accordion<'t> {
    pub fn new(title: &'t str) -> Accordion<'t> {
        Accordion { title }
    }

    /// `body` only runs while the section is open or still closing.
    #[track_caller]
    pub fn show<'a>(
        self,
        ui: &mut Ui<'a>,
        open: &mut bool,
        body: impl FnOnce(&mut Ui<'a>),
    ) -> Response {
        const HEADER: f32 = 44.0;
        let id = ui.id();
        let theme = ui.theme().clone();
        let width = ui.available_width();
        let t = ui
            .animate(id, 0, f32::from(u8::from(*open)), SpringKind::Snappy)
            .max(0.0);
        // The content height measured on the previous frame.
        let content = ui.state(id).a;
        let rect = ui.allocate(vec2(width, HEADER + content * t));
        let header = Rect::new(rect.x, rect.y, rect.w, HEADER);
        let mut response = ui.interact(id, header);
        if response.clicked {
            *open = !*open;
            response.changed = true;
            ui.request_animation();
        }

        ui.fill(rect, theme.radius, theme.surface);
        ui.stroke(rect, theme.radius, 1.0, theme.border);
        ui.text_in(
            Rect::new(header.x + 16.0, header.y, header.w - 56.0, HEADER),
            &ellipsize(self.title, 14.0, Weight::Semibold, header.w - 56.0),
            14.0,
            Weight::Semibold,
            theme.text,
            Align::Left,
        );
        let chevron = if *open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        ui.icon(
            chevron,
            Rect::new(header.right() - 34.0, header.center().y - 9.0, 18.0, 18.0),
            theme.text_dim,
        );
        if ui.focus_ring_visible(id) {
            ui.stroke(header.expand(3.0), theme.radius + 3.0, 2.0, theme.accent);
        }

        if *open || t > 0.001 {
            let window = Rect::new(rect.x, header.bottom(), rect.w, rect.h - HEADER);
            let area = Rect::new(
                rect.x + 16.0,
                header.bottom(),
                rect.w - 32.0,
                f32::MAX / 4.0,
            );
            let used = ui.clip(window, 0.0, |ui| ui.at_measured(area, body).1);
            let measured = used + 14.0;
            if (measured - content).abs() > 0.5 {
                ui.request_animation();
            }
            ui.state(id).a = measured;
        }
        // Report the whole section, not only the clickable header.
        response.rect = rect;
        response
    }
}
