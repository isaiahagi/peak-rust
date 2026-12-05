//! The smallest useful app.
//!
//! `cargo run --release --example hello`

use peak_rust::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut count = 0;
    let mut name = String::new();
    let options = WindowOptions::new("Hello peak-rust").size(440.0, 360.0);

    peak_rust::run(options, move |ui| {
        ui.card(|ui| {
            ui.title("Hello");
            TextField::new(&mut name).placeholder("Your name").show(ui);
            let greeting = if name.is_empty() { "friend" } else { &name };
            ui.caption(&format!("Nice to meet you, {greeting}."));
            let label = format!("Clicked {count} times");
            if Button::new(&label).shine().pill().show(ui).clicked {
                count += 1;
            }
        });
    })
}
