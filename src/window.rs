//! Native window runner built on `winit` and `softbuffer`.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key as WinitKey, ModifiersState, NamedKey};
use winit::window::{CursorIcon as WinitCursor, Window, WindowId};

use crate::geom::vec2;
use crate::input::{Event, Key};
use crate::theme::Theme;
use crate::ui::{CursorIcon, Runtime, Ui};

const FRAME: Duration = Duration::from_micros(16_600);

/// Title, size and theme of the window.
#[derive(Clone, Debug)]
pub struct WindowOptions {
    pub title: String,
    pub width: f32,
    pub height: f32,
    pub theme: Theme,
    /// Smallest size the user can drag the window to.
    pub min_size: Option<(f32, f32)>,
    pub resizable: bool,
}

impl WindowOptions {
    pub fn new(title: impl Into<String>) -> WindowOptions {
        WindowOptions {
            title: title.into(),
            width: 800.0,
            height: 600.0,
            theme: Theme::dark(),
            min_size: None,
            resizable: true,
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn min_size(mut self, width: f32, height: f32) -> Self {
        self.min_size = Some((width, height));
        self
    }

    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }
}

type Surface = softbuffer::Surface<Rc<Window>, Rc<Window>>;

struct Host<F> {
    options: WindowOptions,
    app: F,
    runtime: Runtime,
    window: Option<(Rc<Window>, Surface)>,
    modifiers: ModifiersState,
    clipboard: Option<arboard::Clipboard>,
    last_frame: Instant,
    animating: bool,
    /// The window contents were lost and must be presented again.
    exposed: bool,
    error: Option<Box<dyn std::error::Error>>,
}

impl<F: FnMut(&mut Ui<'_>)> Host<F> {
    fn open(&mut self, events: &ActiveEventLoop) -> Result<(), Box<dyn std::error::Error>> {
        let mut attributes = Window::default_attributes()
            .with_title(self.options.title.clone())
            .with_inner_size(LogicalSize::new(self.options.width, self.options.height))
            .with_resizable(self.options.resizable);
        if let Some((width, height)) = self.options.min_size {
            attributes = attributes.with_min_inner_size(LogicalSize::new(width, height));
        }
        let window = Rc::new(events.create_window(attributes)?);
        let context = softbuffer::Context::new(window.clone())?;
        let surface = softbuffer::Surface::new(&context, window.clone())?;
        window.request_redraw();
        self.window = Some((window, surface));
        Ok(())
    }

    fn redraw(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some((window, surface)) = &mut self.window else {
            return Ok(());
        };
        let size = window.inner_size();
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            // Minimized.
            self.animating = false;
            return Ok(());
        };
        let scale = window.scale_factor() as f32;
        let now = Instant::now();
        let dt = if self.animating {
            (now - self.last_frame).as_secs_f32()
        } else {
            // Waking from idle: advance one nominal frame, not the whole pause.
            FRAME.as_secs_f32()
        };
        self.last_frame = now;

        let output = self.runtime.frame(
            size.width as f32 / scale,
            size.height as f32 / scale,
            scale,
            dt,
            &mut self.app,
        );
        self.animating = output.animating;
        window.set_cursor(match output.cursor {
            CursorIcon::Default => WinitCursor::Default,
            CursorIcon::Pointer => WinitCursor::Pointer,
            CursorIcon::Text => WinitCursor::Text,
        });
        if let (Some(text), Some(clipboard)) = (output.copied, &mut self.clipboard) {
            // A busy clipboard is not worth stopping the app for.
            let _ = clipboard.set_text(text);
        }

        if output.redrawn || self.exposed {
            surface.resize(width, height)?;
            let mut buffer = surface.buffer_mut()?;
            let canvas = self.runtime.canvas();
            let (cw, ch) = (canvas.width(), canvas.height());
            for y in 0..size.height as usize {
                let row = &mut buffer[y * size.width as usize..][..size.width as usize];
                let source = y.min(ch - 1) * cw;
                for (x, out) in row.iter_mut().enumerate() {
                    let i = (source + x.min(cw - 1)) * 4;
                    let p = &canvas.pixels()[i..i + 3];
                    *out = u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2]);
                }
            }
            window.pre_present_notify();
            buffer.present()?;
            self.exposed = false;
        }
        Ok(())
    }

    fn send(&mut self, event: Event) {
        self.runtime.event(event);
        if let Some((window, _)) = &self.window {
            window.request_redraw();
        }
    }

    fn keyboard(&mut self, key: &WinitKey, text: Option<&str>) {
        let shift = self.modifiers.shift_key();
        let command = self.modifiers.control_key() || self.modifiers.super_key();
        if command && !self.modifiers.alt_key() {
            if let WinitKey::Character(c) = key {
                match c.to_lowercase().as_str() {
                    "a" => self.send(Event::Key(Key::SelectAll)),
                    "c" => self.send(Event::Key(Key::Copy)),
                    "x" => self.send(Event::Key(Key::Cut)),
                    "v" => {
                        if let Some(t) = self.clipboard.as_mut().and_then(|c| c.get_text().ok()) {
                            self.send(Event::Paste(t));
                        }
                    }
                    _ => {}
                }
                return;
            }
        }
        // Ctrl on Windows and Linux, Option on macOS.
        let word = self.modifiers.control_key() || self.modifiers.alt_key();
        let named = match key {
            WinitKey::Named(NamedKey::ArrowLeft) if shift => Some(Key::SelectLeft),
            WinitKey::Named(NamedKey::ArrowRight) if shift => Some(Key::SelectRight),
            WinitKey::Named(NamedKey::Home) if shift => Some(Key::SelectHome),
            WinitKey::Named(NamedKey::End) if shift => Some(Key::SelectEnd),
            WinitKey::Named(NamedKey::ArrowLeft) if word => Some(Key::WordLeft),
            WinitKey::Named(NamedKey::ArrowRight) if word => Some(Key::WordRight),
            WinitKey::Named(NamedKey::Backspace) if word => Some(Key::DeleteWordBack),
            WinitKey::Named(NamedKey::Delete) if word => Some(Key::DeleteWordForward),
            WinitKey::Named(NamedKey::Enter) if shift => Some(Key::NewLine),
            WinitKey::Named(NamedKey::Enter) => Some(Key::Enter),
            WinitKey::Named(NamedKey::Backspace) => Some(Key::Backspace),
            WinitKey::Named(NamedKey::Delete) => Some(Key::Delete),
            WinitKey::Named(NamedKey::ArrowLeft) => Some(Key::Left),
            WinitKey::Named(NamedKey::ArrowRight) => Some(Key::Right),
            WinitKey::Named(NamedKey::ArrowUp) => Some(Key::Up),
            WinitKey::Named(NamedKey::ArrowDown) => Some(Key::Down),
            WinitKey::Named(NamedKey::Home) => Some(Key::Home),
            WinitKey::Named(NamedKey::End) => Some(Key::End),
            WinitKey::Named(NamedKey::Tab) if shift => Some(Key::BackTab),
            WinitKey::Named(NamedKey::Tab) => Some(Key::Tab),
            WinitKey::Named(NamedKey::Escape) => Some(Key::Escape),
            WinitKey::Named(NamedKey::Space) => Some(Key::Space),
            _ => None,
        };
        if let Some(k) = named {
            self.send(Event::Key(k));
        }
        // Space is both an activation key and a character.
        if matches!(
            key,
            WinitKey::Character(_) | WinitKey::Named(NamedKey::Space)
        ) {
            if let Some(t) = text {
                self.send(Event::Text(t.to_string()));
            }
        }
    }
}

impl<F: FnMut(&mut Ui<'_>)> ApplicationHandler for Host<F> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_none() {
            if let Err(e) = self.open(events) {
                self.error = Some(e);
                events.exit();
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let scale = self
            .window
            .as_ref()
            .map_or(1.0, |(w, _)| w.scale_factor() as f32);
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.redraw() {
                    self.error = Some(e);
                    events.exit();
                }
            }
            WindowEvent::Resized(_)
            | WindowEvent::ScaleFactorChanged { .. }
            | WindowEvent::Occluded(false)
            | WindowEvent::Focused(true) => {
                self.exposed = true;
                if let Some((window, _)) = &self.window {
                    window.request_redraw();
                }
            }
            // The release may never arrive once another window has focus.
            WindowEvent::Focused(false) => self.send(Event::PointerCancel),
            WindowEvent::CursorMoved { position, .. } => {
                self.send(Event::PointerMoved(vec2(
                    position.x as f32 / scale,
                    position.y as f32 / scale,
                )));
            }
            WindowEvent::CursorLeft { .. } => self.send(Event::PointerLeft),
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => self.send(match state {
                ElementState::Pressed => Event::PointerDown,
                ElementState::Released => Event::PointerUp,
            }),
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y * 48.0,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / scale,
                };
                self.send(Event::Scroll(-dy));
            }
            WindowEvent::Touch(touch) => {
                let at = vec2(
                    touch.location.x as f32 / scale,
                    touch.location.y as f32 / scale,
                );
                self.send(Event::PointerMoved(at));
                match touch.phase {
                    TouchPhase::Started => self.send(Event::PointerDown),
                    TouchPhase::Ended => {
                        self.send(Event::PointerUp);
                        self.send(Event::PointerLeft);
                    }
                    TouchPhase::Cancelled => self.send(Event::PointerCancel),
                    TouchPhase::Moved => {}
                }
            }
            WindowEvent::ModifiersChanged(m) => self.modifiers = m.state(),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                self.keyboard(&event.logical_key, event.text.as_deref());
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        // Sleep until there is input, unless something is animating.
        if !self.animating {
            events.set_control_flow(ControlFlow::Wait);
            return;
        }
        let next = self.last_frame + FRAME;
        if Instant::now() >= next {
            if let Some((window, _)) = &self.window {
                window.request_redraw();
            }
            events.set_control_flow(ControlFlow::Wait);
        } else {
            events.set_control_flow(ControlFlow::WaitUntil(next));
        }
    }
}

/// Open a window and call `app` for every frame until it is closed.
pub fn run(
    options: WindowOptions,
    app: impl FnMut(&mut Ui<'_>),
) -> Result<(), Box<dyn std::error::Error>> {
    let events = EventLoop::new()?;
    let mut host = Host {
        runtime: Runtime::new(options.theme.clone()),
        options,
        app,
        window: None,
        modifiers: ModifiersState::empty(),
        clipboard: arboard::Clipboard::new().ok(),
        last_frame: Instant::now(),
        animating: false,
        exposed: true,
        error: None,
    };
    events.run_app(&mut host)?;
    match host.error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}
