//! **peak-rust**: a lightweight, modern UI component library for Rust.
//!
//! Liquid glass, smooth animated buttons, continuous rounded corners and a set of
//! AI-style components, drawn by a small software renderer. The same code runs in a
//! native window and in the browser through WebAssembly.
//!
//! ```no_run
//! use peak_rust::prelude::*;
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let mut count = 0;
//!     peak_rust::run(WindowOptions::new("Hello peak-rust"), move |ui| {
//!         ui.title("Hello");
//!         if Button::new(&format!("Clicked {count} times")).show(ui).clicked {
//!             count += 1;
//!         }
//!     })
//! }
//! ```
//!
//! Without the `window` feature, drive a [`Runtime`] yourself: feed it [`Event`](input::Event)s,
//! call [`Runtime::frame`] and copy [`Runtime::canvas`] wherever you like.

#![forbid(unsafe_code)]
#![warn(missing_debug_implementations)]

pub mod anim;
pub mod color;
pub mod components;
pub mod geom;
pub mod input;
pub mod render;
pub mod theme;
mod ui;

#[cfg(all(feature = "window", not(target_arch = "wasm32")))]
mod window;

pub use ui::{Align, CursorIcon, FrameOutput, Id, Response, Runtime, Ui};

#[cfg(all(feature = "window", not(target_arch = "wasm32")))]
pub use window::{run, WindowOptions};

/// Everything you usually need.
pub mod prelude {
    pub use crate::anim::{ease, Spring, SpringKind};
    pub use crate::color::Color;
    pub use crate::components::*;
    pub use crate::geom::{vec2, Rect, Vec2};
    pub use crate::input::{Event, Key};
    pub use crate::render::{Canvas, GlassStyle, Icon, Paint, Weight};
    pub use crate::theme::{Theme, Tone};
    pub use crate::{Align, CursorIcon, FrameOutput, Id, Response, Runtime, Ui};

    #[cfg(all(feature = "window", not(target_arch = "wasm32")))]
    pub use crate::{run, WindowOptions};
}
