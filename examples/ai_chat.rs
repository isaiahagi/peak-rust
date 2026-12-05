//! A minimal chat window. Replace `fake_model` with your own model client.
//!
//! `cargo run --release --example ai_chat`

use peak_rust::prelude::*;

fn fake_model(prompt: &str) -> String {
    format!("You said: \"{prompt}\". Connect a real model to get a real answer.")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut draft = String::new();
    let mut history: Vec<(bool, String)> = Vec::new();
    // The reply being streamed and how long it has been going.
    let mut streaming: Option<(String, f32)> = None;
    let options = WindowOptions::new("peak-rust chat").size(560.0, 700.0);

    peak_rust::run(options, move |ui| {
        let screen = ui.screen();
        let height = screen.h - 48.0 - 120.0;

        ui.scroll(height, true, |ui| {
            if history.is_empty() {
                ui.title("What are we building?");
            }
            for (user, text) in &history {
                if *user {
                    ChatBubble::user(text).show(ui);
                } else {
                    ChatBubble::assistant(text).show(ui);
                }
            }
            if let Some((reply, age)) = &streaming {
                let chars = (age * 60.0) as usize;
                ChatBubble::assistant(reply).streaming(chars).show(ui);
            }
        });

        let mut done = false;
        if let Some((reply, age)) = &mut streaming {
            *age += ui.dt();
            ui.request_animation();
            done = *age * 60.0 >= reply.chars().count() as f32;
        }
        if done {
            if let Some((reply, _)) = streaming.take() {
                history.push((false, reply));
            }
        }

        let bar = Rect::new(24.0, screen.h - 24.0 - 98.0, screen.w - 48.0, 98.0);
        ui.at(bar, |ui| {
            let response = PromptBar::new(&mut draft)
                .busy(streaming.is_some())
                .show(ui);
            if response.stop {
                streaming = None;
            }
            if let Some(prompt) = response.submitted {
                streaming = Some((fake_model(&prompt), 0.0));
                history.push((true, prompt));
            }
        });
    })
}
