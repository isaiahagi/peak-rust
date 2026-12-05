//! Render the showcase scenes to PNG files without opening a window.
//!
//! `cargo run --release --example screenshots`

#[path = "gallery/app.rs"]
mod app;

use std::fs::{self, File};
use std::io::BufWriter;
use std::time::Instant;

use peak_rust::prelude::*;

const SCALE: f32 = 2.0;
const DT: f32 = 1.0 / 60.0;

fn save(canvas: &Canvas, path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = BufWriter::new(File::create(path)?);
    let mut encoder = png::Encoder::new(file, canvas.width() as u32, canvas.height() as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Best);
    encoder.write_header()?.write_image_data(canvas.pixels())?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().map_or("docs/screenshots", String::as_str);
    let width: f32 = args.get(1).and_then(|w| w.parse().ok()).unwrap_or(720.0);
    let light = args.iter().any(|a| a == "light");
    fs::create_dir_all(out)?;

    for (scene, name) in app::SCENES.iter().enumerate() {
        let theme = if light { Theme::light() } else { Theme::dark() };
        let mut runtime = Runtime::new(theme);
        let mut showcase = app::Showcase::default();

        let mut height = app::fixed_height(scene).unwrap_or(900.0);
        // Run a few seconds so springs settle and demos are mid action.
        let frames = match scene {
            4 => 150,
            5 => 330,
            6 => 100,
            _ => 90,
        };
        let (mut spent, mut redraws) = (0.0, 0u32);
        for frame in 0..frames {
            // Toasts expire, so add them close to the end.
            if (scene == app::CHAT && frame == 0) || (scene == 6 && frame == 60) {
                showcase.pose(scene);
            }
            let start = Instant::now();
            let mut used = 0.0;
            let output = runtime.frame(width, height, SCALE, DT, |ui| {
                let screen = ui.screen();
                used = showcase.scene(ui, scene, screen);
            });
            // Time only the frames that were actually rasterized.
            if output.redrawn && frame >= frames - 30 {
                spent += start.elapsed().as_secs_f64() * 1000.0;
                redraws += 1;
            }
            if app::fixed_height(scene).is_none() && frame < 5 {
                height = used.ceil();
            }
        }
        let file = format!("{out}/{}.png", name.to_lowercase());
        save(runtime.canvas(), &file)?;
        let average = spent / f64::from(redraws.max(1));
        println!("{file}  {width}x{height}  {redraws} redraws, {average:.1} ms each");
    }
    Ok(())
}
