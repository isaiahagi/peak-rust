//! The showcase scenes. The native gallery, the screenshot tool and the web page
//! all draw from this one file.

use peak_rust::prelude::*;
use peak_rust::render::measure;

pub const SCENES: [&str; 8] = [
    "Home", "Buttons", "Controls", "Liquid", "Chat", "Agent", "Feedback", "More",
];

pub const HOME: usize = 0;
pub const LIQUID: usize = 3;
pub const CHAT: usize = 4;

const SNIPPET: &str = r#"let reply = Button::new("Ask the agent")
    .shine()
    .icon(Icon::ArrowUp)
    .pill()
    .show(ui);

if reply.clicked {
    agent.start(); // your code
}"#;

struct Message {
    user: bool,
    text: String,
}

/// All state used by the scenes.
pub struct Showcase {
    // buttons
    pub clicks: u32,
    loading_until: f32,
    // controls
    wifi: bool,
    motion: bool,
    updates: bool,
    terms: bool,
    volume: f32,
    plan: usize,
    name: String,
    secret: String,
    // glass
    tab: usize,
    dock: usize,
    lens: Option<Vec2>,
    dragging: bool,
    // chat
    messages: Vec<Message>,
    pub draft: String,
    reply: Option<(String, f32)>,
    // agent
    tool_open: bool,
    level: f32,
    // feedback
    toasts: Toasts,
    progress: f32,
    // more
    page: usize,
    density: usize,
    quantity: i64,
    details_open: bool,
    brightness: f32,
}

impl Default for Showcase {
    fn default() -> Showcase {
        Showcase {
            clicks: 0,
            loading_until: 0.0,
            wifi: true,
            motion: true,
            updates: false,
            terms: true,
            volume: 0.62,
            plan: 1,
            name: String::new(),
            secret: "correct horse".into(),
            tab: 0,
            dock: 0,
            lens: None,
            dragging: false,
            messages: vec![
                Message {
                    user: true,
                    text: "Can I build an AI app UI in pure Rust?".into(),
                },
                Message {
                    user: false,
                    text: "Yes. peak-rust ships a prompt bar, chat bubbles, thinking states and \
                           agent timelines. Type below and press Enter to try it."
                        .into(),
                },
            ],
            draft: String::new(),
            reply: None,
            tool_open: true,
            level: 0.5,
            toasts: Toasts::default(),
            progress: 0.68,
            page: 0,
            density: 1,
            quantity: 3,
            details_open: true,
            brightness: 60.0,
        }
    }
}

/// Scenes that fill a fixed canvas instead of flowing to their content height.
#[allow(dead_code)] // not every host that includes this file needs it
pub fn fixed_height(scene: usize) -> Option<f32> {
    match scene {
        HOME => Some(470.0),
        LIQUID => Some(540.0),
        CHAT => Some(560.0),
        _ => None,
    }
}

impl Showcase {
    /// Draw `scene` inside `area` and return the height it used.
    pub fn scene(&mut self, ui: &mut Ui<'_>, scene: usize, area: Rect) -> f32 {
        match scene {
            HOME => self.home(ui, area),
            LIQUID => self.liquid(ui, area),
            CHAT => self.chat(ui, area),
            _ => {
                let inner = area.shrink(if area.w < 520.0 { 18.0 } else { 28.0 });
                let pad = inner.y - area.y;
                ui.at(inner, |ui| {
                    match scene {
                        1 => self.buttons(ui),
                        2 => self.controls(ui),
                        5 => self.agent(ui),
                        7 => self.more(ui),
                        _ => self.feedback(ui),
                    }
                    ui.available().y - inner.y + pad
                })
            }
        }
    }

    fn home(&mut self, ui: &mut Ui<'_>, area: Rect) -> f32 {
        let theme = ui.theme().clone();
        backdrop(ui, area);
        let compact = area.w < 560.0;
        let w = (area.w - 32.0).min(560.0);
        let card = Rect::new(area.center().x - w * 0.5, area.y + 52.0, w, 252.0);

        // A disc and a ring drift behind the card so the glass has something to bend.
        ui.request_animation();
        // 30 updates a second: the renderer skips the frames in between.
        let t = (ui.time() * 30.0).floor() / 30.0;
        let side = if compact { 80.0 } else { 124.0 };
        let drift = |i: f32, dx: f32, dy: f32| {
            let p = vec2(
                card.center().x + w * dx + (t * 0.6 + i * 2.0).sin() * 24.0,
                card.y + card.h * dy + (t * 0.8 + i).cos() * 18.0,
            );
            Rect::from_center(p, side, side)
        };
        ui.fill(drift(0.0, -0.50, 0.16), side * 0.5, theme.text);
        ui.stroke(drift(1.0, 0.49, 0.80), side * 0.5, side * 0.17, theme.text);

        let veil = if theme.dark {
            Color::rgba(34, 34, 34, 125)
        } else {
            Color::rgba(255, 255, 255, 90)
        };
        ui.glass(
            card,
            36.0,
            GlassStyle {
                blur: 14.0,
                refraction: 30.0,
                bezel: 28.0,
                dispersion: 0.0,
                ..GlassStyle::liquid().tint(veil)
            },
        );
        let line = |ui: &mut Ui<'_>, y: f32, text: &str, size: f32, weight: Weight, ink: Color| {
            ui.text_in(
                Rect::new(card.x, card.y + y, card.w, size * 1.4),
                text,
                size,
                weight,
                ink,
                Align::Center,
            );
        };
        let title = if compact { 38.0 } else { 54.0 };
        line(ui, 30.0, "peak-rust", title, Weight::Semibold, theme.text);
        let sub = if compact { 13.0 } else { 15.5 };
        let dim = theme.text.alpha(0.62);
        line(
            ui,
            104.0,
            "Liquid glass, smooth buttons and AI components.",
            sub,
            Weight::Medium,
            theme.text,
        );
        line(
            ui,
            128.0,
            "Native Rust. No browser engine.",
            sub,
            Weight::Regular,
            dim,
        );

        let label = if self.clicks == 0 {
            "Try me".to_string()
        } else {
            format!("Clicked {}", self.clicks)
        };
        let primary_w = measure(&label, 14.0, Weight::Semibold) + 62.0;
        let glass_w = measure("Liquid", 14.0, Weight::Semibold) + 36.0;
        let total = primary_w + glass_w + 12.0;
        let row = Rect::new(
            card.center().x - total * 0.5 - 2.0,
            card.y + 176.0,
            total + 8.0,
            42.0,
        );
        ui.row_at(row, |ui| {
            if Button::new(&label)
                .shine()
                .pill()
                .trailing_icon(Icon::ArrowRight)
                .show(ui)
                .clicked
            {
                self.clicks += 1;
            }
            if Button::new("Liquid").glass().pill().show(ui).clicked {
                self.clicks += 1;
            }
        });

        let icons = [
            Icon::Home,
            Icon::Search,
            Icon::Plus,
            Icon::Bell,
            Icon::Sliders,
        ];
        let dock_w = 52.0 * icons.len() as f32 + 20.0;
        let slot = Rect::new(
            area.center().x - dock_w * 0.5,
            area.bottom() - 108.0,
            dock_w,
            90.0,
        );
        ui.at(slot, |ui| {
            let _ = Dock::new(&mut self.dock, &icons).show(ui);
        });
        area.h
    }

    fn buttons(&mut self, ui: &mut Ui<'_>) {
        section(ui, "Variants");
        ui.wrap(|ui| {
            if Button::new("Primary").show(ui).clicked {
                self.clicks += 1;
            }
            Button::new("Shine").shine().show(ui);
            Button::new("Secondary").secondary().show(ui);
            Button::new("Outline").outline().show(ui);
            Button::new("Ghost").ghost().show(ui);
            Button::new("Delete").danger().show(ui);
        });
        section(ui, "Sizes and shapes");
        ui.wrap(|ui| {
            Button::new("Small").small().pill().show(ui);
            Button::new("Medium").pill().show(ui);
            Button::new("Large pill").large().pill().shine().show(ui);
            Button::new("Continue")
                .large()
                .trailing_icon(Icon::ArrowRight)
                .show(ui);
        });
        section(ui, "Icons and states");
        let loading = ui.time() < self.loading_until;
        ui.wrap(|ui| {
            Button::new("Generate").shine().icon(Icon::Bolt).show(ui);
            let label = if loading { "Deploying" } else { "Deploy" };
            if Button::new(label)
                .secondary()
                .icon(Icon::Bolt)
                .loading(loading)
                .show(ui)
                .clicked
            {
                self.loading_until = ui.time() + 2.5;
            }
            Button::new("Disabled").enabled(false).show(ui);
            for (i, icon) in [Icon::Heart, Icon::Plus, Icon::Mic, Icon::Copy]
                .into_iter()
                .enumerate()
            {
                ui.keyed(i, |ui| {
                    let r = IconButton::new(icon).show(ui);
                    ui.tooltip(&r, ["Like", "New", "Record", "Copy"][i]);
                });
            }
        });
        Button::new("Full width button")
            .full_width()
            .large()
            .shine()
            .show(ui);
        ui.caption(&format!(
            "Primary pressed {} times. Tab moves focus, Enter presses.",
            self.clicks
        ));
    }

    fn controls(&mut self, ui: &mut Ui<'_>) {
        ui.centered(440.0, |ui| {
            let w = ui.available_width();
            ui.column(w, |ui| {
                ui.card(|ui| {
                    ui.heading("Preferences");
                    Toggle::new(&mut self.wifi)
                        .label("Wi-Fi sync")
                        .spread()
                        .show(ui);
                    Toggle::new(&mut self.motion)
                        .label("Smooth motion")
                        .spread()
                        .show(ui);
                    ui.divider();
                    Checkbox::new(&mut self.updates, "Email me release notes").show(ui);
                    Checkbox::new(&mut self.terms, "Share anonymous crash reports").show(ui);
                    ui.divider();
                    ui.row(|ui| {
                        ui.label("Volume");
                        ui.caption(&format!("{:.0}%", self.volume * 100.0));
                    });
                    Slider::new(&mut self.volume, 0.0..=1.0).show(ui);
                    Segmented::new(&mut self.plan, &["Free", "Pro", "Team"])
                        .full_width()
                        .show(ui);
                    TextField::new(&mut self.name)
                        .placeholder("Project name")
                        .icon(Icon::User)
                        .show(ui);
                    TextField::new(&mut self.secret).password().show(ui);
                });
            });
        });
    }

    fn liquid(&mut self, ui: &mut Ui<'_>, area: Rect) -> f32 {
        let theme = ui.theme().clone();
        backdrop(ui, area);
        // Crisp lettering makes the refraction easy to see.
        ui.clip(area, 0.0, |ui| {
            let size = (area.w * 0.17).min(132.0);
            let word_w = measure("LIQUID", size, Weight::Semibold);
            ui.text_in(
                Rect::new(
                    area.center().x - word_w * 0.5,
                    area.y + 112.0,
                    word_w,
                    size * 1.2,
                ),
                "LIQUID",
                size,
                Weight::Semibold,
                theme.text,
                Align::Left,
            );
        });

        let top = Rect::new(area.x + 16.0, area.y + 20.0, area.w - 32.0, 52.0);
        let tabs = ["Today", "Library", "Search"];
        ui.at(top, |ui| {
            ui.centered(360.0, |ui| {
                LiquidTabs::new(&mut self.tab, &tabs).show(ui);
            });
        });

        // A lens you can drag. It melts into the fixed drop when they meet.
        let home = vec2(area.x + area.w * 0.74, area.y + 196.0);
        let anchor = Rect::from_center(vec2(area.x + area.w * 0.22, area.y + 196.0), 92.0, 92.0);
        let at = self.lens.unwrap_or(home);
        let lens = Rect::from_center(at, 128.0, 128.0);
        let id = ui.id();
        let grab = ui.interact(id, lens);
        if grab.held || (grab.hovered && ui.input().pressed) {
            self.dragging = true;
        }
        if !ui.input().down {
            self.dragging = false;
        }
        if self.dragging {
            if let Some(p) = ui.input().pointer {
                self.lens = Some(vec2(
                    p.x.min(area.right() - 40.0).max(area.x + 40.0),
                    p.y.min(area.bottom() - 40.0).max(area.y + 40.0),
                ));
            }
        }
        ui.liquid(
            vec![(anchor, 46.0), (lens, 64.0)],
            46.0,
            GlassStyle::clear(),
        );

        let w = (area.w - 32.0).min(460.0);
        let panel = Rect::new(area.center().x - w * 0.5, area.y + 300.0, w, 214.0);
        // A ring peeking out from behind shows how much the frost softens.
        ui.stroke(
            Rect::new(panel.right() - 74.0, panel.y - 38.0, 112.0, 112.0),
            56.0,
            20.0,
            theme.text,
        );
        let style = if theme.dark {
            GlassStyle::smoked()
        } else {
            GlassStyle::frosted().tint(Color::WHITE.alpha(0.45))
        };
        ui.at(panel, |ui| {
            ui.glass_card(style, |ui| {
                ui.paragraph(
                    "Frosted panel",
                    18.0,
                    Weight::Semibold,
                    theme.text,
                    Align::Left,
                );
                ui.paragraph(
                    "Drag the lens above. Glass blurs, refracts and lights whatever is behind it.",
                    13.5,
                    Weight::Regular,
                    theme.text.alpha(0.76),
                    Align::Left,
                );
                ui.wrap(|ui| {
                    Button::new("Glass").glass().pill().show(ui);
                    Button::new("With icon")
                        .glass()
                        .pill()
                        .icon(Icon::Bolt)
                        .show(ui);
                    IconButton::new(Icon::Heart)
                        .style(ButtonStyle::Glass)
                        .show(ui);
                });
            });
        });
        area.h
    }

    fn send(&mut self, text: String) {
        let lower = text.to_lowercase();
        let reply = if lower.contains("glass") {
            "Use ui.glass(rect, radius, GlassStyle::liquid()). Blur, tint, refraction and rim \
             light are all fields on the style."
        } else if lower.contains("button") {
            "Button::new(\"Deploy\").gradient().pill().show(ui) gives you lift on hover, a \
             springy press and a ripple from the pointer."
        } else if lower.contains("agent") {
            "AgentSteps, ToolCall, Thinking and Orb cover the working states of an agent. Feed \
             them your own status values."
        } else {
            "This demo reply is scripted. Wire PromptBar to your model and stream tokens into \
             ChatBubble::assistant."
        };
        self.messages.push(Message { user: true, text });
        self.reply = Some((reply.to_string(), 0.0));
        // Keep the demo's memory use flat.
        if self.messages.len() > 24 {
            self.messages.drain(..2);
        }
    }

    fn chat(&mut self, ui: &mut Ui<'_>, area: Rect) -> f32 {
        let inner = area.shrink(if area.w < 520.0 { 12.0 } else { 22.0 });
        let column_w = inner.w.min(720.0);
        let column = Rect::new(
            inner.center().x - column_w * 0.5,
            inner.y,
            column_w,
            inner.h,
        );

        // Advance the scripted reply: think, then stream.
        let mut finished = false;
        if let Some((full, age)) = &mut self.reply {
            *age += ui.dt();
            ui.request_animation();
            finished = (*age - 1.1) * 70.0 > full.chars().count() as f32;
        }
        if finished {
            if let Some((text, _)) = self.reply.take() {
                self.messages.push(Message { user: false, text });
            }
        }

        let ideas = ["Show me glass", "Best button?", "Agent states"];
        let suggest_h = if column.w < 420.0 { 84.0 } else { 44.0 };
        // The prompt bar grows with its text, so reserve what it needs.
        let lines =
            peak_rust::render::wrap_ranges(&self.draft, 15.0, Weight::Regular, column.w - 36.0);
        let bar_h = 22.0 * lines.len().clamp(1, 5) as f32 + 76.0;
        let history_h = (column.h - bar_h - suggest_h - 24.0).max(80.0);

        let mut picked = None;
        let mut sent = None;
        let mut stopped = false;
        ui.at(column, |ui| {
            ui.scroll(history_h, true, |ui| {
                for m in &self.messages {
                    if m.user {
                        ChatBubble::user(&m.text).show(ui);
                    } else {
                        ChatBubble::assistant(&m.text).show(ui);
                    }
                }
                if let Some((full, age)) = &self.reply {
                    if *age < 1.1 {
                        ChatBubble::assistant("").typing().show(ui);
                    } else {
                        let chars = ((age - 1.1) * 70.0) as usize;
                        ChatBubble::assistant(full).streaming(chars).show(ui);
                    }
                }
            });
            let slot = Rect::new(column.x, column.y + history_h + 8.0, column.w, suggest_h);
            ui.at(slot, |ui| picked = Suggestions::new(&ideas).show(ui));
            let bar = Rect::new(column.x, column.bottom() - bar_h, column.w, bar_h);
            ui.at(bar, |ui| {
                let r = PromptBar::new(&mut self.draft)
                    .placeholder("Ask about peak-rust")
                    .model("peak-1")
                    .busy(self.reply.is_some())
                    .show(ui);
                sent = r.submitted;
                stopped = r.stop;
                if r.attach {
                    self.toasts
                        .push("Hook up your file picker here", Tone::Accent);
                }
                if r.mic {
                    self.toasts
                        .push("Hook up your microphone here", Tone::Accent);
                }
            });
        });
        if stopped {
            if let Some((full, age)) = self.reply.take() {
                let chars = ((age - 1.1).max(0.0) * 70.0) as usize;
                let text: String = full.chars().take(chars).collect();
                if !text.is_empty() {
                    self.messages.push(Message { user: false, text });
                }
            }
        }
        if let Some(i) = picked {
            sent = Some(ideas[i].to_string());
        }
        if let Some(text) = sent {
            if self.reply.is_none() {
                self.send(text);
            }
        }
        self.toasts.show(ui);
        area.h
    }

    fn agent(&mut self, ui: &mut Ui<'_>) {
        let t = ui.time();
        // The demo agent repeats a ten second run.
        let phase = t % 10.0;
        let status = |start: f32, end: f32| {
            if phase >= end {
                Status::Done
            } else if phase >= start {
                Status::Running
            } else {
                Status::Pending
            }
        };
        ui.centered(520.0, |ui| {
            let w = ui.available_width();
            ui.column(w, |ui| {
                ui.row(|ui| {
                    Orb::new(76.0)
                        .level(0.35 + 0.35 * (t * 2.3).sin().abs() * self.level)
                        .show(ui);
                    ui.column(ui.available_width(), |ui| {
                        Thinking::new("Working on it").elapsed(phase).show(ui);
                        VoiceWave::new(self.level).bars(28).show(ui);
                    });
                });
                ui.row(|ui| {
                    ui.caption("Intensity");
                    Slider::new(&mut self.level, 0.0..=1.0)
                        .width((ui.available_width()).min(220.0))
                        .show(ui);
                });
                ui.card(|ui| {
                    ui.heading("Fix the failing build");
                    AgentSteps::new(&[
                        AgentStep::new("Read the project", "14 files in src/", status(0.0, 2.0)),
                        AgentStep::new("Find the cause", "borrow of moved value", status(2.0, 4.5)),
                        AgentStep::new("Write the patch", "src/ui.rs", status(4.5, 7.0)),
                        AgentStep::new("Run the tests", "cargo test", status(7.0, 9.0)),
                    ])
                    .show(ui);
                });
                ToolCall::new("cargo", "test --workspace")
                    .status(status(7.0, 9.0))
                    .output(
                        "Sample output shown by this demo. Put your tool's real result here and \
                         the card grows to fit it.",
                    )
                    .show(ui, &mut self.tool_open);
                CodeBlock::new("rust", SNIPPET).show(ui);
                ui.row(|ui| {
                    ProgressRing::new(phase / 10.0).show(ui);
                    ui.column(ui.available_width(), |ui| {
                        ui.label("Context window");
                        ui.caption("Show token use with a ProgressRing.");
                    });
                });
            });
        });
    }

    fn feedback(&mut self, ui: &mut Ui<'_>) {
        ui.centered(520.0, |ui| {
            let w = ui.available_width();
            ui.column(w, |ui| {
                section(ui, "Badges and avatars");
                ui.wrap(|ui| {
                    Badge::new("Stable").tone(Tone::Success).dot().show(ui);
                    Badge::new("Beta").tone(Tone::Accent).show(ui);
                    Badge::new("Slow").tone(Tone::Warning).dot().show(ui);
                    Badge::new("Failed").tone(Tone::Danger).show(ui);
                    Badge::new("Draft").show(ui);
                });
                ui.wrap(|ui| {
                    Avatar::new("IA").online().show(ui);
                    Avatar::new("RS").show(ui);
                    Avatar::new("UI").show(ui);
                    Spinner::new().size(28.0).show(ui);
                    TypingDots.show(ui);
                    ProgressRing::new(self.progress).show(ui);
                });
                section(ui, "Progress and loading");
                ProgressBar::new(self.progress).show(ui);
                ProgressBar::indeterminate().show(ui);
                Slider::new(&mut self.progress, 0.0..=1.0).show(ui);
                ui.card(|ui| {
                    Skeleton::new(180.0, 16.0).show(ui);
                    Skeleton::new(f32::MAX, 12.0).show(ui);
                    Skeleton::new(260.0, 12.0).show(ui);
                });
                section(ui, "Toasts");
                ui.wrap(|ui| {
                    if Button::new("Success").secondary().show(ui).clicked {
                        self.toasts.push("Changes saved", Tone::Success);
                    }
                    if Button::new("Warning").secondary().show(ui).clicked {
                        self.toasts.push("Token budget almost used", Tone::Warning);
                    }
                    if Button::new("Error").secondary().show(ui).clicked {
                        self.toasts.push("Could not reach the model", Tone::Danger);
                    }
                });
                ui.space(70.0);
            });
        });
        self.toasts.show(ui);
    }

    fn more(&mut self, ui: &mut Ui<'_>) {
        ui.centered(520.0, |ui| {
            let w = ui.available_width();
            ui.column(w, |ui| {
                Tabs::new(&mut self.page, &["Choices", "Details", "Shortcuts"]).show(ui);
                section(ui, "Radio group and stepper");
                RadioGroup::new(&mut self.density, &["Compact", "Comfortable", "Roomy"]).show(ui);
                Stepper::new(&mut self.quantity, 0..=10).show(ui);
                section(ui, "Slider in steps of ten, and disabled controls");
                Slider::new(&mut self.brightness, 0.0..=100.0)
                    .step(10.0)
                    .show(ui);
                let mut locked = true;
                ui.wrap(|ui| {
                    Toggle::new(&mut locked)
                        .label("Locked")
                        .enabled(false)
                        .show(ui);
                    Checkbox::new(&mut locked, "Managed")
                        .enabled(false)
                        .show(ui);
                });
                Alert::new(
                    "Heads up",
                    "An alert stays in the page for as long as you keep drawing it.",
                )
                .show(ui);
                Accordion::new("What is an accordion?").show(ui, &mut self.details_open, |ui| {
                    ui.caption("A section that slides open. Its content is only built when shown.");
                });
                section(ui, "Keycaps");
                ui.wrap(|ui| {
                    Kbd::new("Ctrl").show(ui);
                    Kbd::new("\u{2190}").show(ui);
                    ui.caption("moves by word");
                    Kbd::new("Shift").show(ui);
                    Kbd::new("\u{2192}").show(ui);
                    ui.caption("selects");
                });
            });
        });
    }

    /// Open the app in a lively state for screenshots.
    #[allow(dead_code)]
    pub fn pose(&mut self, scene: usize) {
        if scene == CHAT {
            self.draft = "Make the buttons glow".into();
            self.send("How do I make liquid glass?".into());
        } else if scene == 6 {
            self.toasts.push("Changes saved", Tone::Success);
        }
    }
}

fn section(ui: &mut Ui<'_>, title: &str) {
    let color = ui.theme().text_faint;
    ui.paragraph(title, 12.5, Weight::Semibold, color, Align::Left);
}

/// A flat ground with a fine grid, something for glass to bend.
fn backdrop(ui: &mut Ui<'_>, area: Rect) {
    const STEP: f32 = 34.0;
    let theme = ui.theme().clone();
    ui.fill(area, 0.0, theme.bg);
    let ink = theme.text.alpha(if theme.dark { 0.14 } else { 0.10 });
    let mut x = area.x + (area.w % STEP) * 0.5;
    while x < area.right() {
        ui.fill(Rect::new(x.floor(), area.y, 1.0, area.h), 0.0, ink);
        x += STEP;
    }
    let mut y = area.y + STEP * 0.5;
    while y < area.bottom() {
        ui.fill(Rect::new(area.x, y.floor(), area.w, 1.0), 0.0, ink);
        y += STEP;
    }
}
