//! WebAssembly host for the showcase. It exposes a tiny C ABI, so no bindings
//! generator is needed: JavaScript sends events, asks for a frame and copies the
//! RGBA pixels out of linear memory into a `<canvas>`.

#[path = "../../examples/gallery/app.rs"]
mod app;

use std::cell::RefCell;

use peak_rust::prelude::*;

struct Instance {
    runtime: Runtime,
    showcase: app::Showcase,
    scene: usize,
    width: f32,
    height: f32,
    scale: f32,
    content: f32,
    copied: String,
}

thread_local! {
    static INSTANCES: RefCell<Vec<Instance>> = const { RefCell::new(Vec::new()) };
}

fn with<R: Default>(id: u32, f: impl FnOnce(&mut Instance) -> R) -> R {
    INSTANCES.with(|all| {
        all.borrow_mut()
            .get_mut(id as usize)
            .map(f)
            .unwrap_or_default()
    })
}

fn theme(dark: u32) -> Theme {
    if dark != 0 {
        Theme::dark()
    } else {
        Theme::light()
    }
}

/// Create a demo for `scene` and return its handle.
#[no_mangle]
pub extern "C" fn pr_create(scene: u32, dark: u32) -> u32 {
    INSTANCES.with(|all| {
        let mut all = all.borrow_mut();
        all.push(Instance {
            runtime: Runtime::new(theme(dark)),
            showcase: app::Showcase::default(),
            scene: (scene as usize).min(app::SCENES.len() - 1),
            width: 640.0,
            height: 400.0,
            scale: 1.0,
            content: 0.0,
            copied: String::new(),
        });
        (all.len() - 1) as u32
    })
}

/// Height of scenes with a fixed canvas, or `0` for scenes that size to content.
#[no_mangle]
pub extern "C" fn pr_fixed_height(scene: u32) -> f32 {
    app::fixed_height(scene as usize).unwrap_or(0.0)
}

#[no_mangle]
pub extern "C" fn pr_resize(id: u32, width: f32, height: f32, scale: f32) {
    with(id, |i| {
        i.width = width.clamp(1.0, 4096.0);
        i.height = height.clamp(1.0, 4096.0);
        i.scale = scale.clamp(0.5, 3.0);
    });
}

#[no_mangle]
pub extern "C" fn pr_theme(id: u32, dark: u32) {
    with(id, |i| i.runtime.set_theme(theme(dark)));
}

/// `kind`: 0 move, 1 down, 2 up, 3 leave, 4 cancel.
#[no_mangle]
pub extern "C" fn pr_pointer(id: u32, kind: u32, x: f32, y: f32) {
    with(id, |i| {
        if kind < 3 {
            i.runtime.event(Event::PointerMoved(vec2(x, y)));
        }
        match kind {
            1 => i.runtime.event(Event::PointerDown),
            2 => i.runtime.event(Event::PointerUp),
            3 => i.runtime.event(Event::PointerLeft),
            4 => i.runtime.event(Event::PointerCancel),
            _ => {}
        }
    });
}

#[no_mangle]
pub extern "C" fn pr_scroll(id: u32, delta: f32) {
    with(id, |i| i.runtime.event(Event::Scroll(delta)));
}

#[no_mangle]
pub extern "C" fn pr_char(id: u32, code: u32) {
    if let Some(c) = char::from_u32(code) {
        with(id, |i| i.runtime.event(Event::Text(c.to_string())));
    }
}

/// Keys in the order of this table; `app.js` uses the same indices.
const KEYS: [Key; 25] = [
    Key::Enter,
    Key::NewLine,
    Key::Backspace,
    Key::Delete,
    Key::Left,
    Key::Right,
    Key::Up,
    Key::Down,
    Key::Home,
    Key::End,
    Key::Tab,
    Key::BackTab,
    Key::Escape,
    Key::Space,
    Key::SelectAll,
    Key::Copy,
    Key::Cut,
    Key::WordLeft,
    Key::WordRight,
    Key::DeleteWordBack,
    Key::DeleteWordForward,
    Key::SelectLeft,
    Key::SelectRight,
    Key::SelectHome,
    Key::SelectEnd,
];

#[no_mangle]
pub extern "C" fn pr_key(id: u32, key: u32) {
    if let Some(&key) = KEYS.get(key as usize) {
        with(id, |i| i.runtime.event(Event::Key(key)));
    }
}

/// Advance one frame. Bits of the result: 1 redrawn, 2 animating, 4 pointer
/// cursor, 8 text cursor, 16 clipboard text waiting.
#[no_mangle]
pub extern "C" fn pr_frame(id: u32, dt: f32) -> u32 {
    with(id, |i| {
        let Instance {
            runtime,
            showcase,
            scene,
            content,
            ..
        } = i;
        let out = runtime.frame(i.width, i.height, i.scale, dt, |ui| {
            let screen = ui.screen();
            *content = showcase.scene(ui, *scene, screen);
        });
        let mut flags = u32::from(out.redrawn) | u32::from(out.animating) << 1;
        flags |= match out.cursor {
            CursorIcon::Default => 0,
            CursorIcon::Pointer => 4,
            CursorIcon::Text => 8,
        };
        if let Some(text) = out.copied {
            i.copied = text;
            flags |= 16;
        }
        flags
    })
}

/// Start of the RGBA pixels of the last frame.
#[no_mangle]
pub extern "C" fn pr_pixels(id: u32) -> usize {
    with(id, |i| i.runtime.canvas().pixels().as_ptr() as usize)
}

#[no_mangle]
pub extern "C" fn pr_pixel_width(id: u32) -> u32 {
    with(id, |i| i.runtime.canvas().width() as u32)
}

#[no_mangle]
pub extern "C" fn pr_pixel_height(id: u32) -> u32 {
    with(id, |i| i.runtime.canvas().height() as u32)
}

#[no_mangle]
pub extern "C" fn pr_content_height(id: u32) -> f32 {
    with(id, |i| i.content)
}

#[no_mangle]
pub extern "C" fn pr_copied_ptr(id: u32) -> usize {
    with(id, |i| i.copied.as_ptr() as usize)
}

#[no_mangle]
pub extern "C" fn pr_copied_len(id: u32) -> u32 {
    with(id, |i| i.copied.len() as u32)
}
