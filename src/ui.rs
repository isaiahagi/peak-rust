//! The immediate mode context: layout, interaction, animation state and painting.
//!
//! Your app rebuilds the interface every frame by calling component methods on
//! [`Ui`]. Anything that has to survive between frames (spring positions, focus,
//! scroll offsets) is stored here, keyed by the call site, and dropped as soon as
//! a widget stops being drawn.

use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::panic::Location;

use crate::anim::{Spring, SpringKind};
use crate::color::Color;
use crate::geom::{vec2, Rect, Vec2};
use crate::input::{Event, Input, Key};
use crate::render::{
    line_height, measure, wrap, Canvas, GlassStyle, Icon, Paint, Renderer, Shape, Weight,
};
use crate::theme::Theme;

/// Margin around the root layout.
const ROOT_PADDING: f32 = 24.0;

/// Stable identity of a widget between frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Id(u64);

/// Horizontal alignment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// The mouse cursor the hovered widget asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorIcon {
    #[default]
    Default,
    Pointer,
    Text,
}

/// What happened to a widget this frame.
#[derive(Clone, Copy, Debug)]
pub struct Response {
    pub id: Id,
    pub rect: Rect,
    pub hovered: bool,
    /// The pointer went down on this widget and is still down.
    pub held: bool,
    pub clicked: bool,
    pub focused: bool,
    /// The bound value was modified.
    pub changed: bool,
}

/// Result of [`Runtime::frame`].
#[derive(Clone, Debug, Default)]
pub struct FrameOutput {
    /// The canvas pixels changed and should be presented.
    pub redrawn: bool,
    /// Something is still moving: schedule another frame soon.
    pub animating: bool,
    pub cursor: CursorIcon,
    /// Height the root layout needed, including margins.
    pub content_height: f32,
    /// Text a component wants on the clipboard.
    pub copied: Option<String>,
}

/// Small per widget storage.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct State {
    pub a: f32,
    pub b: f32,
    /// A timestamp in runtime seconds.
    pub t: f32,
    pub caret: usize,
    /// Where a text selection started. It ends at the caret.
    pub anchor: Option<usize>,
    /// Caret position of the last pointer press, to spot double clicks.
    pub press_at: usize,
    /// Pointer height on the previous frame of a scroll drag.
    pub drag: Option<f32>,
    pub flag: bool,
}

#[derive(Default)]
struct Memory {
    frame: u64,
    springs: HashMap<(Id, u8), (Spring, u64)>,
    states: HashMap<Id, (State, u64)>,
    active: Option<Id>,
    focus: Option<Id>,
    focus_visible: bool,
    focus_order: Vec<Id>,
    /// Overlay areas of the last frame and of the one being built. Widgets
    /// underneath them must not react to the pointer.
    blockers: Vec<Rect>,
    next_blockers: Vec<Rect>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Column,
    Row,
    Wrap,
}

struct Layout {
    area: Rect,
    cursor: Vec2,
    direction: Direction,
    gap: f32,
    line: f32,
    line_bottom: f32,
    align: Align,
    count: usize,
    used: Vec2,
}

impl Layout {
    fn new(area: Rect, direction: Direction, gap: f32, line: f32) -> Layout {
        Layout {
            area,
            cursor: vec2(area.x, area.y),
            direction,
            gap,
            line,
            line_bottom: area.y,
            align: Align::Left,
            count: 0,
            used: vec2(area.x, area.y),
        }
    }

    fn next_position(&self) -> Vec2 {
        let gap = if self.count > 0 { self.gap } else { 0.0 };
        match self.direction {
            Direction::Column => vec2(self.cursor.x, self.cursor.y + gap),
            Direction::Row | Direction::Wrap => vec2(self.cursor.x + gap, self.cursor.y),
        }
    }

    fn allocate(&mut self, size: Vec2) -> Rect {
        let mut at = self.next_position();
        let rect = match self.direction {
            Direction::Column => {
                let free = (self.area.w - size.x).max(0.0);
                at.x += match self.align {
                    Align::Left => 0.0,
                    Align::Center => free * 0.5,
                    Align::Right => free,
                };
                let rect = Rect::new(at.x, at.y, size.x, size.y);
                self.cursor.y = rect.bottom();
                rect
            }
            Direction::Row | Direction::Wrap => {
                if self.direction == Direction::Wrap
                    && self.count > 0
                    && at.x + size.x > self.area.right() + 0.5
                {
                    self.cursor.y = self.line_bottom + self.gap;
                    at = vec2(self.area.x, self.cursor.y);
                }
                let y = at.y + ((self.line - size.y) * 0.5).max(0.0);
                let rect = Rect::new(at.x, y, size.x, size.y);
                self.cursor.x = rect.right();
                self.line_bottom = self.line_bottom.max(rect.bottom()).max(at.y + self.line);
                rect
            }
        };
        self.count += 1;
        self.used.x = self.used.x.max(rect.right());
        self.used.y = self.used.y.max(rect.bottom());
        if self.direction != Direction::Column {
            self.used.y = self.used.y.max(self.line_bottom);
        }
        rect
    }

    fn size(&self) -> Vec2 {
        vec2(self.used.x - self.area.x, self.used.y - self.area.y)
    }
}

/// Owns everything that persists: theme, input, animation state and the renderer.
pub struct Runtime {
    theme: Theme,
    queue: VecDeque<Event>,
    input: Input,
    memory: Memory,
    renderer: Renderer,
    previous: Vec<Shape>,
    previous_key: (usize, usize, u32, Color),
    time: f32,
}

impl std::fmt::Debug for Runtime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Runtime")
            .field("frame", &self.memory.frame)
            .field("renderer", &self.renderer)
            .finish()
    }
}

impl Default for Runtime {
    fn default() -> Runtime {
        Runtime::new(Theme::default())
    }
}

impl Runtime {
    pub fn new(theme: Theme) -> Runtime {
        Runtime {
            theme,
            queue: VecDeque::new(),
            input: Input::default(),
            memory: Memory::default(),
            renderer: Renderer::default(),
            previous: Vec::new(),
            previous_key: (0, 0, 0, Color::TRANSPARENT),
            time: 0.0,
        }
    }

    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    /// Queue an input event. Each frame takes events up to the next pointer
    /// release, so clicks that arrive during a slow frame are not merged.
    pub fn event(&mut self, event: Event) {
        self.queue.push_back(event);
    }

    /// The pixels of the last frame.
    pub fn canvas(&self) -> &Canvas {
        self.renderer.canvas()
    }

    /// Number of widgets currently holding animation or input state.
    pub fn retained_states(&self) -> usize {
        self.memory.states.len() + self.memory.springs.len()
    }

    /// Build one frame of `width`×`height` logical pixels at `scale` device pixels
    /// per logical pixel, `dt` seconds after the previous one.
    pub fn frame(
        &mut self,
        width: f32,
        height: f32,
        scale: f32,
        dt: f32,
        build: impl FnOnce(&mut Ui<'_>),
    ) -> FrameOutput {
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;
        while let Some(event) = self.queue.pop_front() {
            let release = matches!(event, Event::PointerUp | Event::PointerCancel);
            self.input.push(event);
            if release {
                break;
            }
        }
        let memory = &mut self.memory;
        memory.frame += 1;
        memory.blockers = std::mem::take(&mut memory.next_blockers);

        if self.input.cancelled {
            memory.active = None;
        }
        if self.input.pressed || self.input.key(Key::Escape) {
            memory.focus = None;
            memory.focus_visible = false;
        }
        let order = std::mem::take(&mut memory.focus_order);
        let step = if self.input.key(Key::Tab) {
            1
        } else if self.input.key(Key::BackTab) {
            -1
        } else {
            0
        };
        if step != 0 && !order.is_empty() {
            let len = order.len() as isize;
            let next = match memory
                .focus
                .and_then(|f| order.iter().position(|&i| i == f))
            {
                Some(i) => (i as isize + step).rem_euclid(len),
                None if step > 0 => 0,
                None => len - 1,
            };
            memory.focus = Some(order[next as usize]);
            memory.focus_visible = true;
        }

        let had_input = self.input.pressed
            || self.input.released
            || self.input.cancelled
            || self.input.scroll != 0.0
            || !self.input.edits.is_empty();

        let screen = Rect::new(0.0, 0.0, width.max(1.0), height.max(1.0));
        let root = Layout::new(
            screen.shrink(ROOT_PADDING),
            Direction::Column,
            self.theme.gap,
            self.theme.control_height,
        );
        let mut ui = Ui {
            theme: self.theme.clone(),
            input: &self.input,
            memory: &mut self.memory,
            shapes: Vec::with_capacity(self.previous.len()),
            overlay: Vec::new(),
            layouts: vec![root],
            clips: vec![screen],
            seen_ids: HashMap::new(),
            salt: 0,
            time: self.time,
            dt,
            screen,
            animating: false,
            cursor: CursorIcon::Default,
            next_theme: None,
            copied: None,
        };
        build(&mut ui);

        let content_height = ui.layouts[0].size().y + ROOT_PADDING * 2.0;
        let Ui {
            mut shapes,
            overlay,
            animating,
            cursor,
            next_theme,
            copied,
            ..
        } = ui;
        shapes.extend(overlay);

        let memory = &mut self.memory;
        if !self.input.down {
            memory.active = None;
        }
        let frame = memory.frame;
        memory.springs.retain(|_, v| v.1 == frame);
        memory.states.retain(|_, v| v.1 == frame);
        if memory
            .focus
            .is_some_and(|f| !memory.focus_order.contains(&f))
        {
            memory.focus = None;
        }

        let w = (width * scale).round().max(1.0) as usize;
        let h = (height * scale).round().max(1.0) as usize;
        let key = (w, h, scale.to_bits(), self.theme.bg);
        let redrawn = key != self.previous_key || shapes != self.previous;
        if redrawn {
            self.renderer.render(&shapes, w, h, scale, self.theme.bg);
            self.previous = shapes;
            self.previous_key = key;
        }
        self.input.end_frame();

        let theme_changed = next_theme.as_ref().is_some_and(|t| *t != self.theme);
        if let Some(theme) = next_theme {
            self.theme = theme;
        }

        FrameOutput {
            redrawn,
            animating: animating || had_input || theme_changed || !self.queue.is_empty(),
            cursor,
            content_height,
            copied,
        }
    }
}

/// The context handed to your app every frame.
pub struct Ui<'a> {
    theme: Theme,
    input: &'a Input,
    memory: &'a mut Memory,
    shapes: Vec<Shape>,
    overlay: Vec<Shape>,
    layouts: Vec<Layout>,
    clips: Vec<Rect>,
    seen_ids: HashMap<u64, u32>,
    salt: u64,
    time: f32,
    dt: f32,
    screen: Rect,
    animating: bool,
    cursor: CursorIcon,
    next_theme: Option<Theme>,
    copied: Option<String>,
}

impl std::fmt::Debug for Ui<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ui").field("screen", &self.screen).finish()
    }
}

impl<'a> Ui<'a> {
    // ---- environment ------------------------------------------------------

    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Switch theme starting with the next frame.
    pub fn set_theme(&mut self, theme: Theme) {
        self.next_theme = Some(theme);
    }

    /// Seconds since the runtime started.
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Seconds since the previous frame.
    pub fn dt(&self) -> f32 {
        self.dt
    }

    /// The whole window in logical pixels.
    pub fn screen(&self) -> Rect {
        self.screen
    }

    pub fn input(&self) -> &Input {
        self.input
    }

    /// Ask for another frame, for anything driven by [`Ui::time`].
    pub fn request_animation(&mut self) {
        self.animating = true;
    }

    pub fn set_cursor(&mut self, cursor: CursorIcon) {
        self.cursor = cursor;
    }

    pub fn copy_text(&mut self, text: impl Into<String>) {
        self.copied = Some(text.into());
    }

    // ---- identity ---------------------------------------------------------

    /// An id derived from the call site, unique within the frame.
    #[track_caller]
    pub fn id(&mut self) -> Id {
        let location = Location::caller();
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (
            location.file(),
            location.line(),
            location.column(),
            self.salt,
        )
            .hash(&mut hasher);
        let base = hasher.finish();
        let count = self.seen_ids.entry(base).or_insert(0);
        *count += 1;
        Id(base.wrapping_add(u64::from(*count).wrapping_mul(0x9E37_79B9_7F4A_7C15)))
    }

    /// Give widgets built inside `f` identities tied to `key`. Use it for items in
    /// lists that can be reordered or removed.
    pub fn keyed<R>(&mut self, key: impl Hash, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let previous = self.salt;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (previous, key).hash(&mut hasher);
        self.salt = hasher.finish();
        let out = f(self);
        self.salt = previous;
        out
    }

    // ---- layout -----------------------------------------------------------

    fn layout(&self) -> &Layout {
        self.layouts.last().expect("root layout")
    }

    /// The free area where the next widget would go.
    pub fn available(&self) -> Rect {
        let l = self.layout();
        let at = l.next_position();
        Rect::new(
            at.x,
            at.y,
            (l.area.right() - at.x).max(0.0),
            (l.area.bottom() - at.y).max(0.0),
        )
    }

    pub fn available_width(&self) -> f32 {
        let l = self.layout();
        if l.direction == Direction::Wrap {
            // Wrapped items may move to a fresh line.
            l.area.w
        } else {
            self.available().w
        }
    }

    /// Reserve space in the current layout.
    pub fn allocate(&mut self, size: Vec2) -> Rect {
        self.layouts.last_mut().expect("root layout").allocate(size)
    }

    /// Extra blank space along the layout direction.
    pub fn space(&mut self, amount: f32) {
        let l = self.layouts.last_mut().expect("root layout");
        if l.direction == Direction::Column {
            l.cursor.y += amount;
            l.used.y = l.used.y.max(l.cursor.y);
        } else {
            l.cursor.x += amount;
        }
    }

    fn nested<R>(&mut self, layout: Layout, f: impl FnOnce(&mut Ui<'a>) -> R) -> (R, Vec2) {
        self.layouts.push(layout);
        let out = f(self);
        let done = self.layouts.pop().expect("pushed above");
        (out, done.size())
    }

    fn flow<R>(&mut self, direction: Direction, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let area = self.available();
        let layout = Layout::new(area, direction, self.theme.gap, self.theme.control_height);
        let (out, size) = self.nested(layout, f);
        self.allocate(size);
        out
    }

    /// Lay children out left to right, vertically centered.
    pub fn row<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        self.flow(Direction::Row, f)
    }

    /// Like [`Ui::row`] but moves to a new line when out of width.
    pub fn wrap<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        self.flow(Direction::Wrap, f)
    }

    /// A vertical stack of a fixed width, useful inside rows.
    pub fn column<R>(&mut self, width: f32, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let mut area = self.available();
        area.w = width;
        let layout = Layout::new(
            area,
            Direction::Column,
            self.theme.gap,
            self.theme.control_height,
        );
        let (out, size) = self.nested(layout, f);
        self.allocate(vec2(width, size.y));
        out
    }

    /// A centered column no wider than `max_width`.
    pub fn centered<R>(&mut self, max_width: f32, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let mut area = self.available();
        let width = area.w.min(max_width);
        let offset = (area.w - width) * 0.5;
        area.x += offset;
        area.w = width;
        let mut layout = Layout::new(
            area,
            Direction::Column,
            self.theme.gap,
            self.theme.control_height,
        );
        layout.align = Align::Center;
        let (out, size) = self.nested(layout, f);
        self.allocate(vec2(offset + width, size.y));
        out
    }

    /// Lay out a column inside an explicit rectangle without taking layout space.
    pub fn at<R>(&mut self, area: Rect, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let layout = Layout::new(
            area,
            Direction::Column,
            self.theme.gap,
            self.theme.control_height,
        );
        self.nested(layout, f).0
    }

    /// Like [`Ui::at`], also reporting the height the content used.
    pub(crate) fn at_measured<R>(
        &mut self,
        area: Rect,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> (R, f32) {
        let layout = Layout::new(
            area,
            Direction::Column,
            self.theme.gap,
            self.theme.control_height,
        );
        let (out, size) = self.nested(layout, f);
        (out, size.y)
    }

    /// A row inside an explicit rectangle, items centered in its height.
    pub fn row_at<R>(&mut self, area: Rect, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let layout = Layout::new(area, Direction::Row, self.theme.gap, area.h);
        self.nested(layout, f).0
    }

    /// Draw `background` behind whatever `f` lays out, with padding around it.
    fn container<R>(
        &mut self,
        padding: f32,
        background: impl FnOnce(&Theme, Rect) -> Vec<Shape>,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> R {
        let outer = self.available();
        let index = self.shapes.len();
        let inner = Layout::new(
            outer.shrink(padding),
            Direction::Column,
            self.theme.gap,
            self.theme.control_height,
        );
        let (out, size) = self.nested(inner, f);
        let rect = Rect::new(outer.x, outer.y, outer.w, size.y + padding * 2.0);
        let shapes = background(&self.theme, rect);
        self.shapes.splice(index..index, shapes);
        self.allocate(vec2(rect.w, rect.h));
        out
    }

    /// An elevated surface with rounded corners.
    pub fn card<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        self.container(
            20.0,
            |theme, rect| {
                let radius = theme.radius_lg;
                vec![
                    Shape::Shadow {
                        rect,
                        radius,
                        offset: vec2(0.0, 10.0),
                        blur: 26.0,
                        paint: Color::BLACK
                            .alpha(if theme.dark { 0.35 } else { 0.10 })
                            .into(),
                    },
                    Shape::Rect {
                        rect,
                        radius,
                        paint: theme.surface.into(),
                    },
                    Shape::Stroke {
                        rect,
                        radius,
                        width: 1.0,
                        paint: theme.border.into(),
                    },
                ]
            },
            f,
        )
    }

    /// A liquid glass surface sized to its content.
    pub fn glass_card<R>(&mut self, style: GlassStyle, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        self.container(
            20.0,
            move |theme, rect| {
                let radius = theme.radius_lg + 4.0;
                let mut shapes = vec![Shape::Glass {
                    blobs: vec![(rect, radius)],
                    merge: 0.0,
                    style,
                }];
                if !theme.dark {
                    shapes.push(Shape::Stroke {
                        rect,
                        radius,
                        width: 1.0,
                        paint: theme.border.into(),
                    });
                }
                shapes
            },
            f,
        )
    }

    /// A vertically scrolling region of fixed height. Use the wheel, or drag a
    /// part of it that is not a widget. With `stick_to_end` it follows new
    /// content until the user scrolls away.
    #[track_caller]
    pub fn scroll<R>(
        &mut self,
        height: f32,
        stick_to_end: bool,
        f: impl FnOnce(&mut Ui<'a>) -> R,
    ) -> R {
        let id = self.id();
        let width = self.available_width();
        let view = self.allocate(vec2(width, height));
        let state = *self.state(id);
        let (mut offset, content) = (state.a, state.b);
        let max = (content - height).max(0.0);
        let hovered = self.input.pointer.is_some_and(|p| view.contains(p));
        // `flag` records that the user scrolled away from the end.
        let mut away = state.flag;
        if hovered && self.input.scroll != 0.0 {
            offset += self.input.scroll;
            away = offset < max - 2.0;
        }
        if self.is_active(id) {
            if let (Some(p), Some(last)) = (self.input.pointer, state.drag) {
                if p.y != last {
                    offset += last - p.y;
                    away = offset < max - 2.0;
                }
            }
        }
        if stick_to_end && !away {
            offset = max;
        }
        offset = offset.clamp(0.0, max);

        let area = Rect::new(view.x, view.y - offset, view.w - 8.0, f32::MAX / 4.0);
        let layout = Layout::new(
            area,
            Direction::Column,
            self.theme.gap,
            self.theme.control_height,
        );
        let (out, size) = self.clip(view, 0.0, |ui| ui.nested(layout, f));

        if (size.y - content).abs() > 0.5 {
            self.request_animation();
        }
        // Widgets inside had the first chance to claim the press.
        if hovered && self.input.pressed && self.memory.active.is_none() {
            self.memory.active = Some(id);
        }
        let drag = self
            .input
            .pointer
            .filter(|_| self.is_active(id) && self.input.down)
            .map(|p| p.y);
        *self.state(id) = State {
            a: offset,
            b: size.y,
            flag: away,
            drag,
            ..State::default()
        };
        if size.y > height {
            let len = (height * height / size.y).max(28.0);
            let travel = offset / (size.y - height).max(1.0);
            let bar = Rect::new(
                view.right() - 4.0,
                view.y + (height - len) * travel,
                4.0,
                len,
            );
            let color = self.theme.text.alpha(0.22);
            self.fill(bar, 2.0, color);
        }
        out
    }

    /// Clip painting and pointer input to a rounded rectangle.
    pub fn clip<R>(&mut self, rect: Rect, radius: f32, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let current = *self.clips.last().expect("screen clip");
        self.clips.push(current.intersect(rect));
        self.shapes.push(Shape::PushClip { rect, radius });
        let out = f(self);
        self.shapes.push(Shape::PopClip);
        self.clips.pop();
        out
    }

    // ---- interaction and animation ---------------------------------------

    fn pointer_over(&self, rect: Rect) -> bool {
        let clip = *self.clips.last().expect("screen clip");
        self.input.pointer.is_some_and(|p| {
            rect.contains(p)
                && clip.contains(p)
                && !self.memory.blockers.iter().any(|b| b.contains(p))
        })
    }

    /// Pointer interaction for something drawn above the page. It wins over
    /// the widgets underneath, starting with the next frame.
    pub(crate) fn overlay_sense(&mut self, id: Id, rect: Rect) -> Response {
        self.memory.next_blockers.push(rect);
        let blockers = std::mem::take(&mut self.memory.blockers);
        let response = self.sense(id, rect);
        self.memory.blockers = blockers;
        if response.hovered {
            self.cursor = CursorIcon::Pointer;
        }
        response
    }

    /// Hover, press, click and keyboard focus for a clickable area.
    pub fn interact(&mut self, id: Id, rect: Rect) -> Response {
        self.memory.focus_order.push(id);
        let mut response = self.sense(id, rect);
        if self.input.pressed && (response.held || response.clicked) {
            self.memory.focus = Some(id);
        }
        response.focused = self.memory.focus == Some(id);
        if response.focused
            && self.memory.focus_visible
            && (self.input.key(Key::Enter) || self.input.key(Key::Space))
        {
            response.clicked = true;
        }
        if response.hovered {
            self.cursor = CursorIcon::Pointer;
        }
        response
    }

    /// Pointer interaction only: no focus and no cursor change.
    pub fn sense(&mut self, id: Id, rect: Rect) -> Response {
        let free = self.memory.active.is_none() || self.memory.active == Some(id);
        let hovered = free && self.pointer_over(rect);
        if hovered && self.input.pressed {
            self.memory.active = Some(id);
        }
        let held = self.memory.active == Some(id);
        let mut clicked = false;
        if held && self.input.released {
            clicked = hovered;
            self.memory.active = None;
        }
        Response {
            id,
            rect,
            hovered,
            held: held && !self.input.released,
            clicked,
            focused: false,
            changed: false,
        }
    }

    /// True when `id` has focus that was reached with the keyboard.
    pub fn focus_ring_visible(&self, id: Id) -> bool {
        self.memory.focus == Some(id) && self.memory.focus_visible
    }

    /// True while a press that started on `id` is still being tracked.
    pub(crate) fn is_active(&self, id: Id) -> bool {
        self.memory.active == Some(id)
    }

    pub(crate) fn has_focus(&self, id: Id) -> bool {
        self.memory.focus == Some(id)
    }

    /// Move keyboard focus to a widget.
    pub fn focus(&mut self, id: Id) {
        self.memory.focus = Some(id);
    }

    /// Spring towards `target` and return the current value. `slot` separates
    /// several animations belonging to one widget.
    pub fn animate(&mut self, id: Id, slot: u8, target: f32, kind: SpringKind) -> f32 {
        let frame = self.memory.frame;
        let entry = self
            .memory
            .springs
            .entry((id, slot))
            .or_insert_with(|| (Spring::new(target, kind), frame));
        entry.1 = frame;
        let spring = &mut entry.0;
        spring.target = target;
        spring.kind = kind;
        if self.theme.reduce_motion {
            spring.value = target;
            spring.velocity = 0.0;
        } else if spring.step(self.dt) {
            self.animating = true;
        }
        spring.value
    }

    /// A `0..1` entrance animation that starts the first time `id` is drawn.
    pub fn appear(&mut self, id: Id) -> f32 {
        let frame = self.memory.frame;
        self.memory.springs.entry((id, u8::MAX)).or_insert_with(|| {
            let mut spring = Spring::new(0.0, SpringKind::Smooth);
            spring.target = 1.0;
            (spring, frame)
        });
        self.animate(id, u8::MAX, 1.0, SpringKind::Smooth)
            .clamp(0.0, 1.0)
    }

    /// Give an animation a push, for example a bounce on click.
    pub fn kick(&mut self, id: Id, slot: u8, velocity: f32) {
        if self.theme.reduce_motion {
            return;
        }
        if let Some((spring, _)) = self.memory.springs.get_mut(&(id, slot)) {
            spring.velocity += velocity;
            self.animating = true;
        }
    }

    pub(crate) fn state(&mut self, id: Id) -> &mut State {
        let frame = self.memory.frame;
        let entry = self
            .memory
            .states
            .entry(id)
            .or_insert((State::default(), frame));
        entry.1 = frame;
        &mut entry.0
    }

    // ---- painting ---------------------------------------------------------

    /// Add a raw shape to the display list.
    pub fn push(&mut self, shape: Shape) {
        self.shapes.push(shape);
    }

    /// Add a shape above everything else, ignoring clips.
    pub fn push_overlay(&mut self, shape: Shape) {
        self.overlay.push(shape);
    }

    pub fn fill(&mut self, rect: Rect, radius: f32, paint: impl Into<Paint>) {
        self.push(Shape::Rect {
            rect,
            radius,
            paint: paint.into(),
        });
    }

    pub fn stroke(&mut self, rect: Rect, radius: f32, width: f32, paint: impl Into<Paint>) {
        self.push(Shape::Stroke {
            rect,
            radius,
            width,
            paint: paint.into(),
        });
    }

    /// A soft shadow (or glow, with a bright paint) `dy` below the rectangle.
    pub fn shadow(&mut self, rect: Rect, radius: f32, dy: f32, blur: f32, paint: impl Into<Paint>) {
        self.push(Shape::Shadow {
            rect,
            radius,
            offset: vec2(0.0, dy),
            blur,
            paint: paint.into(),
        });
    }

    /// A liquid glass surface at an explicit position. On light themes it gets
    /// a hairline so it stays visible against white.
    pub fn glass(&mut self, rect: Rect, radius: f32, style: GlassStyle) {
        self.liquid(vec![(rect, radius)], 0.0, style);
        if !self.theme.dark {
            let edge = self.theme.border;
            self.stroke(rect, radius, 1.0, edge);
        }
    }

    /// Several glass blobs that melt into each other within `merge` pixels.
    pub fn liquid(&mut self, blobs: Vec<(Rect, f32)>, merge: f32, style: GlassStyle) {
        self.push(Shape::Glass {
            blobs,
            merge,
            style,
        });
    }

    /// One line of text, vertically centered in `rect`.
    pub fn text_in(
        &mut self,
        rect: Rect,
        text: &str,
        size: f32,
        weight: Weight,
        paint: impl Into<Paint>,
        align: Align,
    ) {
        let width = measure(text, size, weight);
        let x = match align {
            Align::Left => rect.x,
            Align::Center => rect.x + (rect.w - width) * 0.5,
            Align::Right => rect.right() - width,
        };
        // Inter capitals are about 0.727 em tall.
        let baseline = rect.y + rect.h * 0.5 + size * 0.364;
        self.push(Shape::Text {
            pos: vec2(x, baseline),
            text: text.to_string(),
            size,
            weight,
            paint: paint.into(),
            bounds: Rect::new(x, rect.y, width, rect.h),
        });
    }

    pub fn icon(&mut self, icon: Icon, rect: Rect, color: Color) {
        self.shapes.extend(icon.shapes(rect, color));
    }

    // ---- text widgets -----------------------------------------------------

    /// A wrapped paragraph with full control over its style.
    pub fn paragraph(
        &mut self,
        text: &str,
        size: f32,
        weight: Weight,
        color: Color,
        align: Align,
    ) -> Rect {
        let width = self.available_width();
        let lines = wrap(text, size, weight, width);
        let lh = line_height(size);
        let in_row = self.layout().direction != Direction::Column;
        let used = if in_row && lines.len() == 1 {
            measure(&lines[0], size, weight).ceil()
        } else {
            width
        };
        let rect = self.allocate(vec2(used, lh * lines.len() as f32));
        for (i, line) in lines.iter().enumerate() {
            let r = Rect::new(rect.x, rect.y + lh * i as f32, rect.w, lh);
            self.text_in(r, line, size, weight, color, align);
        }
        rect
    }

    pub fn title(&mut self, text: &str) {
        let color = self.theme.text;
        self.paragraph(text, 28.0, Weight::Semibold, color, Align::Left);
    }

    pub fn heading(&mut self, text: &str) {
        let color = self.theme.text;
        self.paragraph(text, 17.0, Weight::Semibold, color, Align::Left);
    }

    pub fn label(&mut self, text: &str) {
        let (size, color) = (self.theme.font_size, self.theme.text);
        self.paragraph(text, size, Weight::Regular, color, Align::Left);
    }

    pub fn caption(&mut self, text: &str) {
        let color = self.theme.text_dim;
        self.paragraph(text, 12.5, Weight::Regular, color, Align::Left);
    }

    pub fn divider(&mut self) {
        let width = self.available_width();
        let rect = self.allocate(vec2(width, 1.0));
        let color = self.theme.border;
        self.fill(rect, 0.0, color);
    }

    /// Show `text` above a widget after the pointer rests on it.
    pub fn tooltip(&mut self, response: &Response, text: &str) {
        let id = Id(response.id.0 ^ 0x7001_7171);
        let hovered = response.hovered && !response.held;
        let waited = {
            let dt = self.dt;
            let state = self.state(id);
            state.a = if hovered { state.a + dt } else { 0.0 };
            state.a
        };
        if hovered && waited < 0.45 {
            self.request_animation();
        }
        let show = if waited >= 0.45 { 1.0 } else { 0.0 };
        let t = self.animate(id, 0, show, SpringKind::Snappy);
        if t <= 0.01 {
            return;
        }
        let w = measure(text, 12.5, Weight::Medium) + 20.0;
        let anchor = response.rect;
        let x = (anchor.center().x - w * 0.5).clamp(4.0, (self.screen.w - w - 4.0).max(4.0));
        let mut y = anchor.y - 36.0 + (1.0 - t) * 6.0;
        if y < 4.0 {
            y = anchor.bottom() + 8.0;
        }
        let rect = Rect::new(x, y, w, 28.0);
        let (bg, fg) = if self.theme.dark {
            (Color::hex(0xF2F3F7), Color::hex(0x14161D))
        } else {
            (Color::hex(0x14161D), Color::hex(0xF2F3F7))
        };
        let alpha = t.clamp(0.0, 1.0);
        self.overlay.push(Shape::Rect {
            rect,
            radius: 9.0,
            paint: bg.fade(alpha).into(),
        });
        self.overlay.push(Shape::Text {
            pos: vec2(rect.x + 10.0, rect.y + 18.5),
            text: text.to_string(),
            size: 12.5,
            weight: Weight::Medium,
            paint: fg.fade(alpha).into(),
            bounds: rect,
        });
    }
}
