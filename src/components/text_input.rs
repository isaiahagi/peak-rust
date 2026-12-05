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
    /// Longest text the user can enter, in characters.
    pub max_chars: Option<usize>,
}

/// The selected character range, if the anchor and caret differ.
pub(super) fn selection(anchor: Option<usize>, caret: usize) -> Option<(usize, usize)> {
    anchor
        .filter(|&a| a != caret)
        .map(|a| (a.min(caret), a.max(caret)))
}

/// Where a movement key takes the caret.
fn moved(text: &str, caret: usize, key: Key, secret: bool) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    match key {
        Key::Left | Key::SelectLeft => caret.saturating_sub(1),
        Key::Right | Key::SelectRight => (caret + 1).min(len),
        // A secret must not reveal where its words are.
        Key::WordLeft | Key::DeleteWordBack if !secret => word_left(&chars, caret),
        Key::WordRight | Key::DeleteWordForward if !secret => word_right(&chars, caret),
        Key::WordLeft | Key::DeleteWordBack | Key::Home | Key::SelectHome => 0,
        Key::WordRight | Key::DeleteWordForward | Key::End | Key::SelectEnd => len,
        _ => caret,
    }
}

/// Swap the characters in `range` for `with` and put the caret after them.
fn replace(text: &mut String, range: (usize, usize), with: &str, caret: &mut usize) {
    text.replace_range(byte_at(text, range.0)..byte_at(text, range.1), with);
    *caret = range.0 + with.chars().count();
}

/// Apply this frame's keyboard input to `text`. The caret and selection are kept
/// in the widget state of `id`.
pub(super) fn edit(ui: &mut Ui<'_>, id: Id, text: &mut String, rules: Rules) -> Edited {
    let mut out = Edited::default();
    let state = *ui.state(id);
    let len = text.chars().count();
    let mut caret = state.caret.min(len);
    let mut anchor = state.anchor.map(|a| a.min(len));
    let edits = ui.input().edits.clone();
    let mut copied = None;
    let touched = !edits.is_empty();

    for e in edits {
        let selected = selection(anchor, caret);
        let here = selected.unwrap_or((caret, caret));
        let typed = match e {
            Edit::Text(s) => Some(s),
            // Single line fields join pasted lines with spaces.
            Edit::Paste(s) if rules.multiline => Some(s),
            Edit::Paste(s) => Some(s.replace('\n', " ")),
            Edit::Key(Key::NewLine) if rules.multiline => Some("\n".to_string()),
            Edit::Key(key) => {
                match key {
                    Key::Enter | Key::NewLine => out.submitted = true,
                    Key::Backspace | Key::Delete | Key::DeleteWordBack | Key::DeleteWordForward => {
                        let range = selected.unwrap_or_else(|| {
                            let step = match key {
                                Key::Backspace => Key::Left,
                                Key::Delete => Key::Right,
                                other => other,
                            };
                            let to = moved(text, caret, step, rules.secret);
                            (caret.min(to), caret.max(to))
                        });
                        if range.0 < range.1 {
                            replace(text, range, "", &mut caret);
                            out.changed = true;
                        }
                        anchor = None;
                    }
                    Key::Left
                    | Key::Right
                    | Key::WordLeft
                    | Key::WordRight
                    | Key::Home
                    | Key::End => {
                        // Plain arrows collapse a selection to its nearer end.
                        caret = match (key, selected) {
                            (Key::Left, Some((a, _))) => a,
                            (Key::Right, Some((_, b))) => b,
                            _ => moved(text, caret, key, rules.secret),
                        };
                        anchor = None;
                    }
                    Key::SelectLeft | Key::SelectRight | Key::SelectHome | Key::SelectEnd => {
                        anchor.get_or_insert(caret);
                        caret = moved(text, caret, key, rules.secret);
                    }
                    Key::SelectAll => {
                        anchor = Some(0);
                        caret = text.chars().count();
                    }
                    Key::Copy | Key::Cut if !rules.secret => {
                        if let Some((a, b)) = selected {
                            copied = Some(text[byte_at(text, a)..byte_at(text, b)].to_string());
                            if key == Key::Cut {
                                replace(text, (a, b), "", &mut caret);
                                anchor = None;
                                out.changed = true;
                            }
                        }
                    }
                    _ => {}
                }
                None
            }
        };
        if let Some(mut typed) = typed {
            if let Some(max) = rules.max_chars {
                let kept = text.chars().count() - (here.1 - here.0);
                typed = typed.chars().take(max.saturating_sub(kept)).collect();
                if typed.is_empty() && here.0 == here.1 {
                    continue;
                }
            }
            replace(text, here, &typed, &mut caret);
            anchor = None;
            out.changed = true;
        }
    }
    if let Some(c) = copied {
        ui.copy_text(c);
    }
    let now = ui.time();
    let state = ui.state(id);
    state.caret = caret;
    state.anchor = anchor;
    if touched {
        // Keeps the caret solid while typing.
        state.t = now;
    }
    out
}

/// Handle a press or drag that put the caret at `at`. Two quick presses on the
/// same spot select the word there.
pub(super) fn point(ui: &mut Ui<'_>, id: Id, text: &str, at: usize, pressed: bool, secret: bool) {
    const DOUBLE_CLICK: f32 = 0.4;
    let now = ui.time();
    let state = ui.state(id);
    if pressed {
        // `a` holds the time of the last press, offset so zero means never.
        let double = state.a > 0.0 && now - (state.a - 1.0) < DOUBLE_CLICK;
        let same_spot = double && state.press_at == at;
        state.a = now + 1.0;
        state.press_at = at;
        state.caret = at;
        state.anchor = Some(at);
        // `flag` keeps a selected word from being dragged apart.
        state.flag = same_spot;
        if same_spot {
            let chars: Vec<char> = text.chars().collect();
            let (mut from, mut to) = (at.min(chars.len()), at.min(chars.len()));
            if secret {
                (from, to) = (0, chars.len());
            }
            while from > 0 && chars[from - 1].is_alphanumeric() {
                from -= 1;
            }
            while to < chars.len() && chars[to].is_alphanumeric() {
                to += 1;
            }
            state.anchor = Some(from);
            state.caret = to;
        }
    } else if !state.flag {
        state.caret = at;
    }
    state.t = now;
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
    max_chars: Option<usize>,
}

impl<'v> TextField<'v> {
    pub fn new(text: &'v mut String) -> TextField<'v> {
        TextField {
            text,
            placeholder: "",
            icon: None,
            password: false,
            width: None,
            max_chars: None,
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

    /// Stop accepting input after `max` characters.
    pub fn max_length(mut self, max: usize) -> Self {
        self.max_chars = Some(max);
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
        // Remembered before `interact`, which forgets it on release.
        let dragging = ui.is_active(id) && !ui.input().pressed;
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
                max_chars: self.max_chars,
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

        let pressed = ui.input().pressed && response.hovered;
        if pressed || dragging {
            if let Some(p) = ui.input().pointer {
                let at = caret_for_x(&shown, p.x - inner.x + scroll, SIZE);
                point(ui, id, self.text, at, pressed, password);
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
            if let Some((a, b)) = selection(state.anchor, caret).filter(|_| focused) {
                let x = |i: usize| measure(&shown[..byte_at(&shown, i)], SIZE, Weight::Regular);
                ui.fill(
                    Rect::new(origin + x(a), rect.center().y - 10.0, x(b) - x(a), 20.0),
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
