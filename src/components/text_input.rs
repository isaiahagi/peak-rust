//! Single line text field, plus the editing logic shared with the prompt bar.

use crate::anim::SpringKind;
use crate::geom::{vec2, Rect};
use crate::input::{Edit, Key};
use crate::render::{measure, Icon, Weight};
use crate::ui::{Align, CursorIcon, Id, Response, Ui};

/// Byte offset of the character at `index`.
pub(super) fn byte_at(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(i, _)| i)
}

/// The caret position (in characters) closest to `x` pixels into `line`.
pub(super) fn caret_for_x(line: &str, x: f32, size: f32) -> usize {
    let mut width = 0.0;
    let mut buffer = [0; 4];
    for (i, c) in line.chars().enumerate() {
        let advance = measure(c.encode_utf8(&mut buffer), size, Weight::Regular);
        if x < width + advance * 0.5 {
            return i;
        }
        width += advance;
    }
    line.chars().count()
}

/// Start of the word before `from`.
fn word_left(chars: &[char], mut from: usize) -> usize {
    while from > 0 && !chars[from - 1].is_alphanumeric() {
        from -= 1;
    }
    while from > 0 && chars[from - 1].is_alphanumeric() {
        from -= 1;
    }
    from
}

/// End of the word after `from`.
fn word_right(chars: &[char], mut from: usize) -> usize {
    while from < chars.len() && !chars[from].is_alphanumeric() {
        from += 1;
    }
    while from < chars.len() && chars[from].is_alphanumeric() {
        from += 1;
    }
    from
}

#[derive(Default)]
pub(super) struct Edited {
    pub changed: bool,
    pub submitted: bool,
}

/// What an input accepts.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Rules {
    pub multiline: bool,
    /// The text must never leave the field, as in a password.
    pub secret: bool,
}

/// Apply this frame's keyboard input to `text`. The caret and the "everything is
/// selected" flag are kept in the widget state of `id`.
pub(super) fn edit(ui: &mut Ui<'_>, id: Id, text: &mut String, rules: Rules) -> Edited {
    let mut out = Edited::default();
    let state = *ui.state(id);
    let mut caret = state.caret.min(text.chars().count());
    let mut all = state.flag;
    let edits = ui.input().edits.clone();
    let mut copied = None;
    let touched = !edits.is_empty();

    let insert = |text: &mut String, caret: &mut usize, all: &mut bool, s: &str| {
        if *all {
            text.clear();
            *caret = 0;
            *all = false;
        }
        text.insert_str(byte_at(text, *caret), s);
        *caret += s.chars().count();
    };

    for e in edits {
        let len = text.chars().count();
        match e {
            Edit::Text(s) => {
                insert(text, &mut caret, &mut all, &s);
                out.changed = true;
            }
            Edit::Paste(s) => {
                // Single line fields join the lines with spaces.
                let s = if rules.multiline {
                    s
                } else {
                    s.replace('\n', " ")
                };
                insert(text, &mut caret, &mut all, &s);
                out.changed = true;
            }
            Edit::Key(Key::NewLine) if rules.multiline => {
                insert(text, &mut caret, &mut all, "\n");
                out.changed = true;
            }
            Edit::Key(Key::Enter | Key::NewLine) => out.submitted = true,
            Edit::Key(key @ (Key::Backspace | Key::Delete)) => {
                if all {
                    text.clear();
                    caret = 0;
                    all = false;
                    out.changed = true;
                } else if key == Key::Backspace && caret > 0 {
                    caret -= 1;
                    text.remove(byte_at(text, caret));
                    out.changed = true;
                } else if key == Key::Delete && caret < len {
                    text.remove(byte_at(text, caret));
                    out.changed = true;
                }
            }
            Edit::Key(Key::Left) => {
                caret = if all { 0 } else { caret.saturating_sub(1) };
                all = false;
            }
            Edit::Key(Key::Right) => {
                caret = if all { len } else { (caret + 1).min(len) };
                all = false;
            }
            Edit::Key(key @ (Key::WordLeft | Key::WordRight)) => {
                let chars: Vec<char> = text.chars().collect();
                // A secret must not reveal where its words are.
                caret = match key {
                    Key::WordLeft if rules.secret => 0,
                    Key::WordLeft => word_left(&chars, caret),
                    _ if rules.secret => len,
                    _ => word_right(&chars, caret),
                };
                all = false;
            }
            Edit::Key(key @ (Key::DeleteWordBack | Key::DeleteWordForward)) => {
                let chars: Vec<char> = text.chars().collect();
                let (from, to) = match key {
                    _ if all => (0, len),
                    Key::DeleteWordBack if rules.secret => (0, caret),
                    Key::DeleteWordBack => (word_left(&chars, caret), caret),
                    _ if rules.secret => (caret, len),
                    _ => (caret, word_right(&chars, caret)),
                };
                if from < to {
                    text.replace_range(byte_at(text, from)..byte_at(text, to), "");
                    out.changed = true;
                }
                caret = from;
                all = false;
            }
            Edit::Key(Key::Home) => {
                caret = 0;
                all = false;
            }
            Edit::Key(Key::End) => {
                caret = len;
                all = false;
            }
            Edit::Key(Key::SelectAll) => {
                all = len > 0;
                caret = len;
            }
            Edit::Key(Key::Copy) if all && !rules.secret => copied = Some(text.clone()),
            Edit::Key(Key::Cut) if all && !rules.secret => {
                copied = Some(std::mem::take(text));
                caret = 0;
                all = false;
                out.changed = true;
            }
            Edit::Key(_) => {}
        }
    }
    if let Some(c) = copied {
        ui.copy_text(c);
    }
    let now = ui.time();
    let state = ui.state(id);
    state.caret = caret;
    state.flag = all;
    if touched {
        // Keeps the caret solid while typing.
        state.t = now;
    }
    out
}

/// Call once per frame. A field reached with the keyboard starts typing at
/// the end of its text.
pub(super) fn track_focus(ui: &mut Ui<'_>, id: Id, text: &str) {
    let focused = ui.has_focus(id);
    let keyboard = ui.focus_ring_visible(id);
    let state = ui.state(id);
    if focused && state.b == 0.0 && keyboard {
        state.caret = text.chars().count();
    }
    state.b = if focused { 1.0 } else { 0.0 };
}

/// Whether the blinking caret is in its visible phase.
pub(super) fn caret_visible(ui: &mut Ui<'_>, id: Id) -> bool {
    ui.request_animation();
    let since = ui.time() - ui.state(id).t;
    since.rem_euclid(1.06) < 0.6
}

/// A rounded text input with an animated focus glow.
#[derive(Debug)]
#[must_use = "call `show` to draw the field"]
pub struct TextField<'v> {
    text: &'v mut String,
    placeholder: &'v str,
    icon: Option<Icon>,
    password: bool,
    width: Option<f32>,
}

impl<'v> TextField<'v> {
    pub fn new(text: &'v mut String) -> TextField<'v> {
        TextField {
            text,
            placeholder: "",
            icon: None,
            password: false,
            width: None,
        }
    }

    pub fn placeholder(mut self, placeholder: &'v str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Show bullets instead of the characters.
    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Draw the field. `changed` reports edits and `clicked` reports Enter.
    #[track_caller]
    pub fn show(self, ui: &mut Ui<'_>) -> Response {
        const SIZE: f32 = 14.0;
        let id = ui.id();
        let theme = ui.theme().clone();
        let width = self.width.unwrap_or_else(|| ui.available_width());
        let rect = ui.allocate(vec2(width, 44.0));
        let mut response = ui.interact(id, rect);
        response.clicked = false;
        if response.hovered {
            ui.set_cursor(CursorIcon::Text);
        }
        let focused = ui.has_focus(id);
        response.focused = focused;
        track_focus(ui, id, self.text);

        let left = rect.x + if self.icon.is_some() { 40.0 } else { 14.0 };
        let inner = Rect::new(left, rect.y, rect.right() - 14.0 - left, rect.h);
        let password = self.password;
        let mask = |s: &str| {
            if password {
                "•".repeat(s.chars().count())
            } else {
                s.to_string()
            }
        };

        if focused {
            let rules = Rules {
                secret: password,
                ..Rules::default()
            };
            let result = edit(ui, id, self.text, rules);
            response.changed = result.changed;
            response.clicked = result.submitted;
        }

        let shown = mask(self.text);
        let state = *ui.state(id);
        let caret = state.caret.min(shown.chars().count());
        let caret_x = measure(&shown[..byte_at(&shown, caret)], SIZE, Weight::Regular);
        let scroll = if focused {
            (caret_x - inner.w + 2.0).max(0.0)
        } else {
            0.0
        };

        if ui.input().pressed && response.hovered {
            if let Some(p) = ui.input().pointer {
                let at = caret_for_x(&shown, p.x - inner.x + scroll, SIZE);
                let now = ui.time();
                let state = ui.state(id);
                state.caret = at;
                state.flag = false;
                state.t = now;
            }
        }

        let focus = ui.animate(id, 0, if focused { 1.0 } else { 0.0 }, SpringKind::Smooth);
        let hover = ui.animate(
            id,
            1,
            if response.hovered { 1.0 } else { 0.0 },
            SpringKind::Smooth,
        );
        let radius = theme.radius;
        ui.fill(
            rect,
            radius,
            theme.surface_alt.mix(theme.surface, focus * 0.6),
        );
        let edge = theme
            .border
            .mix(theme.text.alpha(0.22), hover)
            .mix(theme.accent, focus);
        ui.stroke(rect, radius, 1.0 + focus * 0.5, edge);

        if let Some(icon) = self.icon {
            ui.icon(
                icon,
                Rect::new(rect.x + 14.0, rect.center().y - 9.0, 18.0, 18.0),
                theme.text_faint.mix(theme.accent, focus),
            );
        }

        let caret_on = focused && caret_visible(ui, id);
        let state = *ui.state(id);
        let placeholder = self.placeholder;
        let empty = shown.is_empty();
        ui.clip(inner.expand(1.0), 0.0, |ui| {
            let origin = inner.x - scroll;
            if state.flag && focused {
                let w = measure(&shown, SIZE, Weight::Regular);
                ui.fill(
                    Rect::new(origin, rect.center().y - 10.0, w, 20.0),
                    4.0,
                    theme.text.alpha(0.22),
                );
            }
            if empty {
                ui.text_in(
                    inner,
                    placeholder,
                    SIZE,
                    Weight::Regular,
                    theme.text_faint,
                    Align::Left,
                );
            } else {
                ui.text_in(
                    Rect::new(origin, rect.y, 0.0, rect.h),
                    &shown,
                    SIZE,
                    Weight::Regular,
                    theme.text,
                    Align::Left,
                );
            }
            if caret_on {
                let x = origin + measure(&shown[..byte_at(&shown, caret)], SIZE, Weight::Regular);
                ui.fill(
                    Rect::new(x, rect.center().y - 9.0, 1.6, 18.0),
                    0.8,
                    theme.accent,
                );
            }
        });
        response
    }
}
