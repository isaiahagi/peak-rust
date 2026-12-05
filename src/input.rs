//! Platform independent input events.

use crate::geom::Vec2;

/// Keys the components react to. Printable text arrives as [`Event::Text`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Enter,
    /// Shift+Enter: a new line in multi line inputs.
    NewLine,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Tab,
    BackTab,
    Escape,
    Space,
    SelectAll,
    Copy,
    Cut,
    /// Move to the previous word (Ctrl or Alt with the left arrow).
    WordLeft,
    WordRight,
    DeleteWordBack,
    DeleteWordForward,
    /// Shift with an arrow, Home or End: grow or shrink the selection.
    SelectLeft,
    SelectRight,
    SelectHome,
    SelectEnd,
}

/// One input event, in logical pixels.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    PointerMoved(Vec2),
    PointerDown,
    PointerUp,
    PointerLeft,
    /// The system took the pointer away (a scroll gesture, lost focus). Any
    /// press in progress ends without a click.
    PointerCancel,
    /// Positive scrolls content up (towards the end).
    Scroll(f32),
    Text(String),
    /// Text from the clipboard. Unlike [`Event::Text`] it may hold line breaks.
    Paste(String),
    Key(Key),
}

/// A keyboard edit, kept in arrival order.
#[derive(Clone, Debug)]
pub(crate) enum Edit {
    Text(String),
    Paste(String),
    Key(Key),
}

/// Input collected for the current frame.
#[derive(Clone, Debug, Default)]
pub struct Input {
    pub pointer: Option<Vec2>,
    pub down: bool,
    /// The primary button went down during this frame.
    pub pressed: bool,
    /// The primary button went up during this frame.
    pub released: bool,
    pub scroll: f32,
    /// The press in progress was cancelled during this frame.
    pub cancelled: bool,
    pub(crate) edits: Vec<Edit>,
    left: bool,
}

impl Input {
    pub(crate) fn push(&mut self, event: Event) {
        match event {
            Event::PointerMoved(p) => {
                self.pointer = Some(p);
                self.left = false;
            }
            Event::PointerDown => {
                self.down = true;
                self.pressed = true;
            }
            Event::PointerUp => {
                if self.down {
                    self.released = true;
                }
                self.down = false;
            }
            // Applied at the end of the frame so a tap that lifts and leaves
            // in the same frame still counts as a click.
            Event::PointerLeft => self.left = true,
            Event::PointerCancel => {
                self.down = false;
                self.pressed = false;
                self.released = false;
                self.cancelled = true;
                self.left = true;
            }
            Event::Scroll(d) => self.scroll += d,
            Event::Text(t) => {
                let t: String = t.chars().filter(|c| !c.is_control()).collect();
                if !t.is_empty() {
                    self.edits.push(Edit::Text(t));
                }
            }
            Event::Paste(t) => {
                let t: String = t
                    .chars()
                    .filter(|&c| c == '\n' || !c.is_control())
                    .collect();
                if !t.is_empty() {
                    self.edits.push(Edit::Paste(t));
                }
            }
            Event::Key(k) => self.edits.push(Edit::Key(k)),
        }
    }

    pub(crate) fn end_frame(&mut self) {
        self.pressed = false;
        self.released = false;
        self.cancelled = false;
        self.scroll = 0.0;
        self.edits.clear();
        if self.left {
            self.pointer = None;
            self.left = false;
        }
    }

    /// True if `key` was pressed this frame.
    pub fn key(&self, key: Key) -> bool {
        self.edits
            .iter()
            .any(|e| matches!(e, Edit::Key(k) if *k == key))
    }
}
