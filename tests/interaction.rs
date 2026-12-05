//! Drive the runtime headlessly: feed events, check what the widgets report.

#[path = "../examples/gallery/app.rs"]
mod app;

use peak_rust::prelude::*;

const DT: f32 = 1.0 / 60.0;

fn frame<R>(rt: &mut Runtime, build: impl FnOnce(&mut Ui<'_>) -> R) -> (R, FrameOutput) {
    let mut result = None;
    let out = rt.frame(400.0, 300.0, 1.0, DT, |ui| result = Some(build(ui)));
    (result.expect("build ran"), out)
}

fn tap(rt: &mut Runtime, at: Vec2) {
    rt.event(Event::PointerMoved(at));
    rt.event(Event::PointerDown);
    rt.event(Event::PointerUp);
}

fn press(rt: &mut Runtime, at: Vec2) {
    rt.event(Event::PointerMoved(at));
    rt.event(Event::PointerDown);
}

#[test]
fn button_reports_one_click() {
    let mut rt = Runtime::default();
    let ui_fn = |ui: &mut Ui<'_>| Button::new("Go").show(ui);
    let (first, _) = frame(&mut rt, ui_fn);
    assert!(!first.clicked);

    press(&mut rt, first.rect.center());
    let (held, _) = frame(&mut rt, ui_fn);
    assert!(held.held && !held.clicked);

    rt.event(Event::PointerUp);
    let (released, _) = frame(&mut rt, ui_fn);
    assert!(released.clicked);
    let (after, _) = frame(&mut rt, ui_fn);
    assert!(!after.clicked);
}

#[test]
fn releasing_outside_cancels_the_click() {
    let mut rt = Runtime::default();
    let ui_fn = |ui: &mut Ui<'_>| Button::new("Go").show(ui);
    let (first, _) = frame(&mut rt, ui_fn);
    press(&mut rt, first.rect.center());
    frame(&mut rt, ui_fn);
    rt.event(Event::PointerMoved(vec2(390.0, 290.0)));
    rt.event(Event::PointerUp);
    assert!(!frame(&mut rt, ui_fn).0.clicked);
}

#[test]
fn quick_tap_that_leaves_in_the_same_frame_still_clicks() {
    let mut rt = Runtime::default();
    let ui_fn = |ui: &mut Ui<'_>| Button::new("Go").show(ui);
    let (first, _) = frame(&mut rt, ui_fn);
    tap(&mut rt, first.rect.center());
    rt.event(Event::PointerLeft);
    assert!(frame(&mut rt, ui_fn).0.clicked);
}

#[test]
fn two_clicks_between_frames_are_both_delivered() {
    let mut rt = Runtime::default();
    let ui_fn = |ui: &mut Ui<'_>| {
        let a = Button::new("A").show(ui);
        let b = Button::new("B").show(ui);
        (a, b)
    };
    let ((a, b), _) = frame(&mut rt, ui_fn);
    tap(&mut rt, a.rect.center());
    tap(&mut rt, b.rect.center());
    let ((a, b), out) = frame(&mut rt, ui_fn);
    assert!(a.clicked && !b.clicked);
    assert!(
        out.animating,
        "asks for the frame that handles the second click"
    );
    let ((a, b), _) = frame(&mut rt, ui_fn);
    assert!(!a.clicked && b.clicked);
}

#[test]
fn disabled_and_loading_buttons_ignore_clicks() {
    let mut rt = Runtime::default();
    let ui_fn = |ui: &mut Ui<'_>| {
        let a = Button::new("A").enabled(false).show(ui);
        let b = Button::new("B").loading(true).show(ui);
        (a, b)
    };
    let ((a, b), _) = frame(&mut rt, ui_fn);
    tap(&mut rt, a.rect.center());
    assert!(!frame(&mut rt, ui_fn).0 .0.clicked);
    tap(&mut rt, b.rect.center());
    assert!(!frame(&mut rt, ui_fn).0 .1.clicked);
}

#[test]
fn keyboard_focus_activates_buttons() {
    let mut rt = Runtime::default();
    let ui_fn = |ui: &mut Ui<'_>| {
        let a = Button::new("A").show(ui).clicked;
        let b = Button::new("B").show(ui).clicked;
        (a, b)
    };
    frame(&mut rt, ui_fn);
    rt.event(Event::Key(Key::Tab));
    frame(&mut rt, ui_fn);
    rt.event(Event::Key(Key::Tab));
    frame(&mut rt, ui_fn);
    rt.event(Event::Key(Key::Enter));
    assert_eq!(frame(&mut rt, ui_fn).0, (false, true));
}

#[test]
fn toggle_and_checkbox_flip_their_value() {
    let mut rt = Runtime::default();
    let (mut a, mut b) = (false, true);
    let build = |ui: &mut Ui<'_>, a: &mut bool, b: &mut bool| {
        let t = Toggle::new(a).label("t").show(ui);
        let c = Checkbox::new(b, "c").show(ui);
        (t.rect.center(), c.rect.center())
    };
    let ((t, c), _) = frame(&mut rt, |ui| build(ui, &mut a, &mut b));
    tap(&mut rt, t);
    frame(&mut rt, |ui| build(ui, &mut a, &mut b));
    tap(&mut rt, c);
    frame(&mut rt, |ui| build(ui, &mut a, &mut b));
    assert!(a);
    assert!(!b);
}

#[test]
fn slider_follows_a_drag_and_stays_in_range() {
    let mut rt = Runtime::default();
    let mut value = 0.0;
    let show = |ui: &mut Ui<'_>, v: &mut f32| Slider::new(v, 0.0..=10.0).show(ui).rect;
    let (rect, _) = frame(&mut rt, |ui| show(ui, &mut value));
    press(&mut rt, rect.center());
    frame(&mut rt, |ui| show(ui, &mut value));
    assert!((value - 5.0).abs() < 0.01, "{value}");
    rt.event(Event::PointerMoved(vec2(5000.0, rect.center().y)));
    frame(&mut rt, |ui| show(ui, &mut value));
    assert_eq!(value, 10.0);
}

#[test]
fn text_field_edits_unicode_safely() {
    let mut rt = Runtime::default();
    let mut text = String::new();
    let show = |ui: &mut Ui<'_>, t: &mut String| TextField::new(t).show(ui);
    let (r, _) = frame(&mut rt, |ui| show(ui, &mut text));
    tap(&mut rt, r.rect.center());
    frame(&mut rt, |ui| show(ui, &mut text));

    rt.event(Event::Text("héllo 🦀".into()));
    frame(&mut rt, |ui| show(ui, &mut text));
    assert_eq!(text, "héllo 🦀");

    rt.event(Event::Key(Key::Backspace));
    rt.event(Event::Key(Key::Home));
    rt.event(Event::Key(Key::Right));
    rt.event(Event::Key(Key::Delete));
    rt.event(Event::Key(Key::Enter));
    let (r, _) = frame(&mut rt, |ui| show(ui, &mut text));
    assert_eq!(text, "hllo ");
    assert!(r.clicked, "Enter is reported");

    rt.event(Event::Key(Key::SelectAll));
    rt.event(Event::Key(Key::Cut));
    let (_, out) = frame(&mut rt, |ui| show(ui, &mut text));
    assert!(text.is_empty());
    assert_eq!(out.copied.as_deref(), Some("hllo "));
}

#[test]
fn prompt_bar_sends_on_enter_and_clears() {
    let mut rt = Runtime::default();
    let mut draft = String::new();
    let show = |ui: &mut Ui<'_>, d: &mut String| PromptBar::new(d).show(ui);
    frame(&mut rt, |ui| show(ui, &mut draft));
    tap(&mut rt, vec2(100.0, 40.0));
    frame(&mut rt, |ui| show(ui, &mut draft));

    rt.event(Event::Text("line one".into()));
    rt.event(Event::Key(Key::NewLine));
    rt.event(Event::Text("line two".into()));
    let (r, _) = frame(&mut rt, |ui| show(ui, &mut draft));
    assert_eq!(r.submitted, None);
    assert_eq!(draft, "line one\nline two");

    rt.event(Event::Key(Key::Enter));
    let (r, _) = frame(&mut rt, |ui| show(ui, &mut draft));
    assert_eq!(r.submitted.as_deref(), Some("line one\nline two"));
    assert!(draft.is_empty());
}

#[test]
fn idle_interfaces_do_not_redraw() {
    let mut rt = Runtime::default();
    let ui_fn = |ui: &mut Ui<'_>| {
        ui.card(|ui| {
            Button::new("Still").show(ui);
        });
    };
    assert!(frame(&mut rt, ui_fn).1.redrawn);
    let (_, second) = frame(&mut rt, ui_fn);
    assert!(!second.redrawn, "nothing changed");
    assert!(!second.animating, "the window may sleep");
}

#[test]
fn animations_settle() {
    let mut rt = Runtime::default();
    let ui_fn = |ui: &mut Ui<'_>| Button::new("Go").show(ui).rect;
    let (rect, _) = frame(&mut rt, ui_fn);
    rt.event(Event::PointerMoved(rect.center()));
    assert!(frame(&mut rt, ui_fn).1.animating);
    let mut last = FrameOutput::default();
    for _ in 0..240 {
        last = frame(&mut rt, ui_fn).1;
    }
    assert!(!last.animating);
}

#[test]
fn state_of_removed_widgets_is_freed() {
    let mut rt = Runtime::default();
    frame(&mut rt, |ui| {
        for i in 0..50 {
            ui.keyed(i, |ui| Button::new("x").show(ui));
        }
    });
    assert!(rt.retained_states() >= 50);
    frame(&mut rt, |_| {});
    assert_eq!(rt.retained_states(), 0);
}

#[test]
fn scroll_moves_content_and_clips_input() {
    let mut rt = Runtime::default();
    let ui_fn = |ui: &mut Ui<'_>| {
        ui.scroll(100.0, false, |ui| {
            let mut rects = Vec::new();
            for i in 0..10 {
                ui.keyed(i, |ui| rects.push(Button::new("row").show(ui)));
            }
            rects
        })
    };
    frame(&mut rt, ui_fn);
    let (before, _) = frame(&mut rt, ui_fn);
    rt.event(Event::PointerMoved(before[0].rect.center()));
    rt.event(Event::Scroll(60.0));
    let (after, _) = frame(&mut rt, ui_fn);
    assert!((before[0].rect.y - after[0].rect.y - 60.0).abs() < 0.5);

    // A row scrolled out of view cannot be clicked.
    let hidden = after[9].rect.center();
    tap(&mut rt, hidden);
    assert!(!frame(&mut rt, ui_fn).0[9].clicked);
}

#[test]
fn every_scene_renders_at_common_sizes() {
    for (w, h, scale) in [(320.0, 640.0, 1.0), (900.0, 700.0, 1.5), (1.0, 1.0, 1.0)] {
        for theme in [Theme::dark(), Theme::light()] {
            let mut rt = Runtime::new(theme);
            let mut showcase = app::Showcase::default();
            showcase.pose(app::CHAT);
            for scene in 0..app::SCENES.len() {
                for _ in 0..3 {
                    rt.frame(w, h, scale, DT, |ui| {
                        let screen = ui.screen();
                        showcase.scene(ui, scene, screen);
                    });
                }
                let canvas = rt.canvas();
                assert_eq!(canvas.width(), (w * scale).round() as usize);
                assert_eq!(canvas.pixels().len(), canvas.width() * canvas.height() * 4);
            }
        }
    }
}

#[test]
fn password_fields_never_reach_the_clipboard() {
    let mut rt = Runtime::default();
    let mut text = String::from("hunter2");
    let show = |ui: &mut Ui<'_>, t: &mut String| TextField::new(t).password().show(ui);
    let (r, _) = frame(&mut rt, |ui| show(ui, &mut text));
    tap(&mut rt, r.rect.center());
    frame(&mut rt, |ui| show(ui, &mut text));
    for key in [Key::Copy, Key::Cut] {
        rt.event(Event::Key(Key::SelectAll));
        rt.event(Event::Key(key));
        let (_, out) = frame(&mut rt, |ui| show(ui, &mut text));
        assert_eq!(out.copied, None);
    }
    assert_eq!(text, "hunter2");
}

#[test]
fn pasting_keeps_lines_only_where_they_belong() {
    let mut rt = Runtime::default();
    let mut draft = String::new();
    let bar = |ui: &mut Ui<'_>, d: &mut String| PromptBar::new(d).show(ui);
    frame(&mut rt, |ui| bar(ui, &mut draft));
    tap(&mut rt, vec2(100.0, 40.0));
    frame(&mut rt, |ui| bar(ui, &mut draft));
    rt.event(Event::Paste(
        "one
two"
        .into(),
    ));
    frame(&mut rt, |ui| bar(ui, &mut draft));
    assert_eq!(
        draft,
        "one
two"
    );

    let mut rt = Runtime::default();
    let mut line = String::new();
    let field = |ui: &mut Ui<'_>, t: &mut String| TextField::new(t).show(ui);
    let (r, _) = frame(&mut rt, |ui| field(ui, &mut line));
    tap(&mut rt, r.rect.center());
    frame(&mut rt, |ui| field(ui, &mut line));
    rt.event(Event::Paste(
        "one
two"
        .into(),
    ));
    frame(&mut rt, |ui| field(ui, &mut line));
    assert_eq!(line, "one two");
}

#[test]
fn a_cancelled_pointer_does_not_click() {
    let mut rt = Runtime::default();
    let ui_fn = |ui: &mut Ui<'_>| Button::new("Go").show(ui);
    let (first, _) = frame(&mut rt, ui_fn);
    press(&mut rt, first.rect.center());
    assert!(frame(&mut rt, ui_fn).0.held);
    rt.event(Event::PointerCancel);
    let (cancelled, _) = frame(&mut rt, ui_fn);
    assert!(!cancelled.held && !cancelled.clicked);
    rt.event(Event::PointerUp);
    assert!(!frame(&mut rt, ui_fn).0.clicked);
}

#[test]
fn tabbing_into_a_field_types_at_the_end() {
    let mut rt = Runtime::default();
    let mut text = String::from("abc");
    let field = |ui: &mut Ui<'_>, t: &mut String| TextField::new(t).show(ui);
    frame(&mut rt, |ui| field(ui, &mut text));
    rt.event(Event::Key(Key::Tab));
    frame(&mut rt, |ui| field(ui, &mut text));
    rt.event(Event::Text("d".into()));
    frame(&mut rt, |ui| field(ui, &mut text));
    assert_eq!(text, "abcd");
}

#[test]
fn escape_releases_focus() {
    let mut rt = Runtime::default();
    let mut text = String::new();
    let field = |ui: &mut Ui<'_>, t: &mut String| TextField::new(t).show(ui);
    let (r, _) = frame(&mut rt, |ui| field(ui, &mut text));
    tap(&mut rt, r.rect.center());
    frame(&mut rt, |ui| field(ui, &mut text));
    rt.event(Event::Key(Key::Escape));
    let (r, _) = frame(&mut rt, |ui| field(ui, &mut text));
    assert!(!r.focused);
    rt.event(Event::Text("ignored".into()));
    frame(&mut rt, |ui| field(ui, &mut text));
    assert!(text.is_empty());
}

#[test]
fn broken_numbers_do_not_spread() {
    let mut rt = Runtime::default();
    let mut value = f32::NAN;
    frame(&mut rt, |ui| {
        Slider::new(&mut value, 2.0..=4.0).show(ui);
        ProgressBar::new(f32::NAN).show(ui);
        ProgressRing::new(f32::INFINITY).show(ui);
        VoiceWave::new(f32::NAN).show(ui);
    });
    assert_eq!(value, 2.0);
}

#[test]
fn long_button_labels_stay_on_screen() {
    let mut rt = Runtime::default();
    let label = "an extremely long button label ".repeat(6);
    let (r, _) = frame(&mut rt, |ui| Button::new(&label).show(ui));
    assert!(r.rect.right() <= 400.0, "{:?}", r.rect);
}

#[test]
fn word_keys_move_and_delete_whole_words() {
    let mut rt = Runtime::default();
    let mut text = String::from("one two three");
    let field = |ui: &mut Ui<'_>, t: &mut String| TextField::new(t).show(ui);
    frame(&mut rt, |ui| field(ui, &mut text));
    rt.event(Event::Key(Key::Tab));
    frame(&mut rt, |ui| field(ui, &mut text));
    rt.event(Event::Key(Key::DeleteWordBack));
    frame(&mut rt, |ui| field(ui, &mut text));
    assert_eq!(text, "one two ");
    rt.event(Event::Key(Key::WordLeft));
    rt.event(Event::Key(Key::WordLeft));
    rt.event(Event::Key(Key::DeleteWordForward));
    frame(&mut rt, |ui| field(ui, &mut text));
    assert_eq!(text, " two ");
}

#[test]
fn shift_arrows_select_and_typing_replaces() {
    let mut rt = Runtime::default();
    let mut text = String::from("hello world");
    let field = |ui: &mut Ui<'_>, t: &mut String| TextField::new(t).show(ui);
    frame(&mut rt, |ui| field(ui, &mut text));
    rt.event(Event::Key(Key::Tab));
    frame(&mut rt, |ui| field(ui, &mut text));

    rt.event(Event::Key(Key::Home));
    for _ in 0..5 {
        rt.event(Event::Key(Key::SelectRight));
    }
    rt.event(Event::Text("bye".into()));
    frame(&mut rt, |ui| field(ui, &mut text));
    assert_eq!(text, "bye world");

    rt.event(Event::Key(Key::SelectEnd));
    rt.event(Event::Key(Key::Copy));
    let (_, out) = frame(&mut rt, |ui| field(ui, &mut text));
    assert_eq!(out.copied.as_deref(), Some(" world"));
}

#[test]
fn dragging_across_a_field_selects_text() {
    let mut rt = Runtime::default();
    let mut text = String::from("drag me");
    let field = |ui: &mut Ui<'_>, t: &mut String| TextField::new(t).show(ui);
    let (r, _) = frame(&mut rt, |ui| field(ui, &mut text));
    press(&mut rt, vec2(r.rect.x + 1.0, r.rect.center().y));
    frame(&mut rt, |ui| field(ui, &mut text));
    rt.event(Event::PointerMoved(vec2(
        r.rect.right() - 1.0,
        r.rect.center().y,
    )));
    rt.event(Event::PointerUp);
    frame(&mut rt, |ui| field(ui, &mut text));
    rt.event(Event::Key(Key::Copy));
    let (_, out) = frame(&mut rt, |ui| field(ui, &mut text));
    assert_eq!(out.copied.as_deref(), Some("drag me"));
}

#[test]
fn double_click_selects_a_word() {
    use peak_rust::render::measure;
    let mut rt = Runtime::default();
    let mut text = String::from("hello world");
    let field = |ui: &mut Ui<'_>, t: &mut String| TextField::new(t).show(ui);
    let (r, _) = frame(&mut rt, |ui| field(ui, &mut text));
    let x = r.rect.x + 14.0 + measure("hello wo", 14.0, Weight::Regular);
    for _ in 0..2 {
        tap(&mut rt, vec2(x, r.rect.center().y));
        frame(&mut rt, |ui| field(ui, &mut text));
    }
    rt.event(Event::Key(Key::Copy));
    let (_, out) = frame(&mut rt, |ui| field(ui, &mut text));
    assert_eq!(out.copied.as_deref(), Some("world"));
}

#[test]
fn arrows_move_through_segments_and_tabs() {
    let mut rt = Runtime::default();
    let (mut a, mut b) = (0, 0);
    let build = |ui: &mut Ui<'_>, a: &mut usize, b: &mut usize| {
        Segmented::new(a, &["x", "y", "z"]).show(ui);
        LiquidTabs::new(b, &["p", "q"]).show(ui);
    };
    frame(&mut rt, |ui| build(ui, &mut a, &mut b));
    rt.event(Event::Key(Key::Tab));
    frame(&mut rt, |ui| build(ui, &mut a, &mut b));
    for _ in 0..4 {
        rt.event(Event::Key(Key::Right));
        frame(&mut rt, |ui| build(ui, &mut a, &mut b));
    }
    assert_eq!((a, b), (2, 0), "stops at the last segment");
    rt.event(Event::Key(Key::Tab));
    frame(&mut rt, |ui| build(ui, &mut a, &mut b));
    rt.event(Event::Key(Key::Right));
    frame(&mut rt, |ui| build(ui, &mut a, &mut b));
    assert_eq!((a, b), (2, 1));
}

#[test]
fn home_and_end_jump_to_the_ends_of_a_slider() {
    let mut rt = Runtime::default();
    let mut v = 5.0;
    let slider = |ui: &mut Ui<'_>, v: &mut f32| Slider::new(v, 0.0..=10.0).show(ui);
    frame(&mut rt, |ui| slider(ui, &mut v));
    rt.event(Event::Key(Key::Tab));
    frame(&mut rt, |ui| slider(ui, &mut v));
    rt.event(Event::Key(Key::End));
    frame(&mut rt, |ui| slider(ui, &mut v));
    assert_eq!(v, 10.0);
    rt.event(Event::Key(Key::Home));
    frame(&mut rt, |ui| slider(ui, &mut v));
    assert_eq!(v, 0.0);
}

#[test]
fn disabled_switches_and_boxes_keep_their_value() {
    let mut rt = Runtime::default();
    let (mut a, mut b) = (false, true);
    let build = |ui: &mut Ui<'_>, a: &mut bool, b: &mut bool| {
        let t = Toggle::new(a).label("t").enabled(false).show(ui);
        let c = Checkbox::new(b, "c").enabled(false).show(ui);
        (t.rect.center(), c.rect.center())
    };
    let ((t, c), _) = frame(&mut rt, |ui| build(ui, &mut a, &mut b));
    tap(&mut rt, t);
    frame(&mut rt, |ui| build(ui, &mut a, &mut b));
    tap(&mut rt, c);
    frame(&mut rt, |ui| build(ui, &mut a, &mut b));
    assert!(!a && b);
}

#[test]
fn stepped_sliders_snap() {
    let mut rt = Runtime::default();
    let mut v = 0.0;
    let slider = |ui: &mut Ui<'_>, v: &mut f32| Slider::new(v, 0.0..=10.0).step(4.0).show(ui);
    let (r, _) = frame(&mut rt, |ui| slider(ui, &mut v));
    press(&mut rt, r.rect.center());
    frame(&mut rt, |ui| slider(ui, &mut v));
    assert!(v == 4.0 || v == 8.0, "{v}");
}

#[test]
fn max_length_limits_typing_and_pasting() {
    let mut rt = Runtime::default();
    let mut text = String::new();
    let field = |ui: &mut Ui<'_>, t: &mut String| TextField::new(t).max_length(5).show(ui);
    frame(&mut rt, |ui| field(ui, &mut text));
    rt.event(Event::Key(Key::Tab));
    frame(&mut rt, |ui| field(ui, &mut text));
    rt.event(Event::Paste("abcdefgh".into()));
    rt.event(Event::Text("z".into()));
    frame(&mut rt, |ui| field(ui, &mut text));
    assert_eq!(text, "abcde");
}

#[test]
fn clicking_a_toast_dismisses_it_and_nothing_underneath() {
    let mut rt = Runtime::default();
    let mut toasts = Toasts::default();
    toasts.push("Saved", Tone::Success);
    let build = |ui: &mut Ui<'_>, toasts: &mut Toasts| {
        let under = Button::new("under").full_width().show(ui);
        toasts.show(ui);
        under.clicked
    };
    for _ in 0..30 {
        frame(&mut rt, |ui| build(ui, &mut toasts));
    }
    tap(&mut rt, vec2(200.0, 38.0));
    assert!(!frame(&mut rt, |ui| build(ui, &mut toasts)).0);
    for _ in 0..30 {
        frame(&mut rt, |ui| build(ui, &mut toasts));
    }
    assert!(toasts.is_empty(), "gone well before its normal lifetime");
}

#[test]
fn dock_reports_which_icon_was_clicked() {
    let mut rt = Runtime::default();
    let mut selected = 0;
    let icons = [Icon::Home, Icon::Search, Icon::Bell];
    let dock = |ui: &mut Ui<'_>, s: &mut usize| Dock::new(s, &icons).show(ui);
    assert_eq!(frame(&mut rt, |ui| dock(ui, &mut selected)).0, None);
    tap(&mut rt, vec2(24.0 + 10.0 + 52.0 * 2.5, 67.0));
    assert_eq!(frame(&mut rt, |ui| dock(ui, &mut selected)).0, Some(2));
    assert_eq!(selected, 2);
}

#[test]
fn dragging_empty_space_scrolls() {
    let mut rt = Runtime::default();
    let list = |ui: &mut Ui<'_>| {
        ui.scroll(100.0, false, |ui| {
            let mut first = ui.allocate(vec2(10.0, 40.0));
            for _ in 0..9 {
                ui.allocate(vec2(10.0, 40.0));
            }
            first.w = 0.0;
            first
        })
    };
    frame(&mut rt, list);
    let (before, _) = frame(&mut rt, list);
    press(&mut rt, vec2(200.0, 100.0));
    frame(&mut rt, list);
    rt.event(Event::PointerMoved(vec2(200.0, 60.0)));
    let (after, _) = frame(&mut rt, list);
    assert!(
        (before.y - after.y - 40.0).abs() < 0.5,
        "{before:?} {after:?}"
    );
}

#[test]
fn reduced_motion_settles_at_once() {
    let mut rt = Runtime::new(Theme::dark().with_reduced_motion());
    let button = |ui: &mut Ui<'_>| Button::new("Go").show(ui).rect;
    let (rect, _) = frame(&mut rt, button);
    rt.event(Event::PointerMoved(rect.center()));
    assert!(!frame(&mut rt, button).1.animating);
}

#[test]
fn radio_buttons_follow_clicks_and_arrows() {
    let mut rt = Runtime::default();
    let mut pick = 0;
    let group = |ui: &mut Ui<'_>, p: &mut usize| RadioGroup::new(p, &["a", "b", "c"]).show(ui);
    let (r, _) = frame(&mut rt, |ui| group(ui, &mut pick));
    tap(&mut rt, vec2(r.rect.x + 10.0, r.rect.bottom() - 14.0));
    assert!(frame(&mut rt, |ui| group(ui, &mut pick)).0.changed);
    assert_eq!(pick, 2);
    rt.event(Event::Key(Key::Up));
    frame(&mut rt, |ui| group(ui, &mut pick));
    assert_eq!(pick, 1);
}

#[test]
fn stepper_counts_within_its_range() {
    let mut rt = Runtime::default();
    let mut n = 0;
    let stepper = |ui: &mut Ui<'_>, n: &mut i64| Stepper::new(n, 0..=2).show(ui).rect;
    let (r, _) = frame(&mut rt, |ui| stepper(ui, &mut n));
    let plus = vec2(r.right() - 18.0, r.center().y);
    let minus = vec2(r.x + 18.0, r.center().y);
    for _ in 0..3 {
        tap(&mut rt, plus);
        frame(&mut rt, |ui| stepper(ui, &mut n));
    }
    assert_eq!(n, 2);
    tap(&mut rt, minus);
    frame(&mut rt, |ui| stepper(ui, &mut n));
    assert_eq!(n, 1);
}

#[test]
fn accordion_opens_and_only_then_builds_its_body() {
    let mut rt = Runtime::default();
    let mut open = false;
    let mut builds = 0;
    let build = |ui: &mut Ui<'_>, open: &mut bool, builds: &mut u32| {
        Accordion::new("More")
            .show(ui, open, |ui| {
                *builds += 1;
                ui.label("inside");
            })
            .rect
    };
    let (closed, _) = frame(&mut rt, |ui| build(ui, &mut open, &mut builds));
    assert_eq!(builds, 0);
    tap(&mut rt, closed.center());
    for _ in 0..40 {
        frame(&mut rt, |ui| build(ui, &mut open, &mut builds));
    }
    let (opened, _) = frame(&mut rt, |ui| build(ui, &mut open, &mut builds));
    assert!(open && builds > 0);
    assert!(opened.h > closed.h + 20.0, "{opened:?}");
}

#[test]
fn alerts_grow_with_their_message() {
    let mut rt = Runtime::default();
    let ((short, long), _) = frame(&mut rt, |ui| {
        let short = Alert::new("Title", "Short.").show(ui);
        let long = Alert::new("Title", &"many words here ".repeat(12))
            .tone(Tone::Danger)
            .show(ui);
        (short, long)
    });
    assert!(long.h > short.h);
    assert_eq!(long.w, short.w);
}

#[test]
fn keycaps_are_at_least_square() {
    let mut rt = Runtime::default();
    let ((a, b), _) = frame(&mut rt, |ui| {
        (Kbd::new("K").show(ui), Kbd::new("Backspace").show(ui))
    });
    assert_eq!(a.w, 26.0);
    assert!(b.w > a.w);
}

#[test]
fn underline_tabs_switch_on_click() {
    let mut rt = Runtime::default();
    let mut tab = 0;
    let tabs = |ui: &mut Ui<'_>, t: &mut usize| Tabs::new(t, &["One", "Two"]).show(ui);
    frame(&mut rt, |ui| tabs(ui, &mut tab));
    tap(&mut rt, vec2(24.0 + 80.0, 44.0));
    assert!(frame(&mut rt, |ui| tabs(ui, &mut tab)).0);
    assert_eq!(tab, 1);
}
