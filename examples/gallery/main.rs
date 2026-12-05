//! Every component in one native window.
//!
//! `cargo run --release --example gallery`

mod app;

use peak_rust::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut showcase = app::Showcase::default();
    let mut scene = app::HOME;
    let options = WindowOptions::new("peak-rust gallery")
        .size(900.0, 760.0)
        .min_size(360.0, 480.0);

    peak_rust::run(options, move |ui| {
        let screen = ui.screen();
        let area = Rect::new(0.0, 66.0, screen.w, screen.h - 66.0);

        let bar = Rect::new(14.0, 14.0, screen.w - 28.0, 38.0);
        ui.row_at(bar, |ui| {
            ui.column(bar.w - 52.0, |ui| {
                Segmented::new(&mut scene, &app::SCENES)
                    .full_width()
                    .show(ui);
            });
            let dark = ui.theme().dark;
            let icon = if dark { Icon::Sun } else { Icon::Moon };
            if IconButton::new(icon).size(38.0).show(ui).clicked {
                ui.set_theme(if dark { Theme::light() } else { Theme::dark() });
            }
        });

        // Tall scenes scroll; full bleed scenes simply fill the window.
        if app::fixed_height(scene).is_some() {
            showcase.scene(ui, scene, area);
        } else {
            ui.keyed(scene, |ui| {
                ui.at(area, |ui| {
                    ui.scroll(area.h, false, |ui| {
                        let view = ui.available();
                        let page = Rect::new(0.0, view.y, screen.w, area.h);
                        let used = showcase.scene(ui, scene, page);
                        ui.allocate(vec2(1.0, used));
                    });
                });
            });
        }
    })
}
