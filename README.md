<p align="center">
  <img src="./assets/icon.svg" width="96" height="96" alt="peak-rust icon">
</p>

<h1 align="center">peak-rust</h1>

<p align="center">
  A lightweight, modern UI component library for Rust.<br>
  Liquid glass, smooth buttons, rounded corners and AI components. Black and white by default.
</p>

<p align="center">
  <a href="https://github.com/isaiahagi/peak-rust/actions/workflows/ci.yml">
    <img src="https://github.com/isaiahagi/peak-rust/actions/workflows/ci.yml/badge.svg" alt="CI status">
  </a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#components">Components</a> ·
  <a href="#keyboard">Keyboard</a> ·
  <a href="#showcase">Showcase</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#limitations">Limitations</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="./docs/screenshots/home-light.png">
    <img src="./docs/screenshots/home.png" width="720" alt="A liquid glass card with two buttons above a glass dock">
  </picture>
</p>

<h2 id="quick-start">Quick start</h2>

<p>Add the crate to your <code>Cargo.toml</code>:</p>

<pre lang="toml"><code>[dependencies]
peak-rust = { git = "https://github.com/isaiahagi/peak-rust" }</code></pre>

<p>A whole app:</p>

<pre lang="rust"><code>use peak_rust::prelude::*;

fn main() -&gt; Result&lt;(), Box&lt;dyn std::error::Error&gt;&gt; {
    let mut count = 0;

    peak_rust::run(WindowOptions::new("Hello"), move |ui| {
        ui.title("Hello");
        let label = format!("Clicked {count} times");
        if Button::new(&amp;label).shine().pill().show(ui).clicked {
            count += 1;
        }
    })
}</code></pre>

<p>Or run the examples from a clone:</p>

<pre lang="sh"><code>cargo run --release --example gallery    # every component
cargo run --release --example ai_chat    # a minimal chat window
cargo run --release --example hello      # the smallest useful app</code></pre>

<h2 id="components">Components</h2>

<table>
  <tr>
    <th align="left">Group</th>
    <th align="left">What you get</th>
  </tr>
  <tr>
    <td><b>Buttons</b></td>
    <td><code>Button</code> (primary, shine, secondary, outline, ghost, danger, glass; three sizes, pill, icons, loading), <code>IconButton</code></td>
  </tr>
  <tr>
    <td><b>Controls</b></td>
    <td><code>Toggle</code>, <code>Checkbox</code>, <code>RadioGroup</code>, <code>Slider</code> (with steps), <code>Stepper</code>, <code>Segmented</code>, <code>Tabs</code>, <code>TextField</code> (password, maximum length)</td>
  </tr>
  <tr>
    <td><b>Liquid glass</b></td>
    <td><code>ui.glass</code>, <code>ui.liquid</code> (merging blobs), <code>ui.glass_card</code>, <code>LiquidTabs</code>, <code>Dock</code></td>
  </tr>
  <tr>
    <td><b>AI</b></td>
    <td><code>PromptBar</code>, <code>ChatBubble</code>, <code>Thinking</code>, <code>TypingDots</code>, <code>Orb</code>, <code>VoiceWave</code>, <code>AgentSteps</code>, <code>ToolCall</code>, <code>Suggestions</code>, <code>CodeBlock</code></td>
  </tr>
  <tr>
    <td><b>Display</b></td>
    <td><code>Badge</code>, <code>Avatar</code>, <code>Alert</code>, <code>Accordion</code>, <code>Kbd</code>, <code>ProgressBar</code>, <code>ProgressRing</code>, <code>Spinner</code>, <code>Skeleton</code>, <code>Toasts</code>, cards, tooltips, scrolling</td>
  </tr>
</table>

<table>
  <tr>
    <td width="50%" valign="top"><img src="./docs/screenshots/buttons.png" alt="Button variants"></td>
    <td width="50%" valign="top"><img src="./docs/screenshots/liquid.png" alt="Liquid glass tabs, lenses and a frosted panel"></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="./docs/screenshots/chat.png" alt="Chat bubbles and prompt bar"></td>
    <td width="50%" valign="top"><img src="./docs/screenshots/agent.png" alt="Agent steps, tool call and code block"></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="./docs/screenshots/controls.png" alt="Toggles, checkboxes, slider and text fields"></td>
    <td width="50%" valign="top"><img src="./docs/screenshots/feedback.png" alt="Badges, avatars, progress and toasts"></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="./docs/screenshots/more.png" alt="Tabs, radio group, stepper, alert, accordion and keycaps"></td>
    <td width="50%" valign="top"></td>
  </tr>
</table>

<h3>Examples</h3>

<p><b>Liquid glass</b></p>

<pre lang="rust"><code>ui.glass(rect, 32.0, GlassStyle::liquid());

// Two drops that melt into each other when close.
ui.liquid(vec![(a, 46.0), (b, 64.0)], 46.0, GlassStyle::clear());</code></pre>

<p><b>AI chat</b></p>

<pre lang="rust"><code>let response = PromptBar::new(&amp;mut draft)
    .model("your-model")
    .busy(streaming)
    .show(ui);

if let Some(prompt) = response.submitted {
    ask_model(prompt); // peak-rust draws the UI, you bring the model
}

ChatBubble::assistant(&amp;reply).streaming(chars_so_far).show(ui);</code></pre>

<p><b>Theming</b></p>

<pre lang="rust"><code>ui.set_theme(Theme::light());

// Want a brand color? The defaults stay black and white.
ui.set_theme(Theme::dark().with_accent(Color::hex(0xFF5A1F), Color::WHITE).with_radius(10.0));

// No springs or ripples, for people who prefer less motion.
ui.set_theme(Theme::dark().with_reduced_motion());</code></pre>

<h2 id="keyboard">Keyboard</h2>

<table>
  <tr><th align="left">Keys</th><th align="left">Action</th></tr>
  <tr><td><kbd>Tab</kbd> / <kbd>Shift</kbd>+<kbd>Tab</kbd></td><td>Move focus</td></tr>
  <tr><td><kbd>Enter</kbd> or <kbd>Space</kbd></td><td>Press the focused control</td></tr>
  <tr><td><kbd>Esc</kbd></td><td>Release focus</td></tr>
  <tr><td>Arrow keys</td><td>Sliders, segments, tabs, radio buttons and steppers</td></tr>
  <tr><td><kbd>Home</kbd> / <kbd>End</kbd></td><td>Ends of a slider or a line of text</td></tr>
  <tr><td><kbd>Ctrl</kbd> or <kbd>Option</kbd> with arrows, <kbd>Backspace</kbd>, <kbd>Delete</kbd></td><td>Move or delete by word</td></tr>
  <tr><td><kbd>Shift</kbd> with arrows, <kbd>Home</kbd>, <kbd>End</kbd></td><td>Select text (drag and double click work too)</td></tr>
  <tr><td><kbd>Ctrl</kbd> or <kbd>Cmd</kbd> with <kbd>A</kbd>, <kbd>C</kbd>, <kbd>X</kbd>, <kbd>V</kbd></td><td>Select all, copy, cut, paste. Password fields never copy.</td></tr>
  <tr><td><kbd>Shift</kbd>+<kbd>Enter</kbd></td><td>New line in the prompt bar</td></tr>
</table>

<h2 id="showcase">Showcase</h2>

<p>
  <code>docs/</code> holds a front page with a live demo of every component group. The demos are this
  library compiled to WebAssembly, not an imitation in HTML. Serve it locally:
</p>

<pre lang="sh"><code>python -m http.server --directory docs 8000
# then open http://localhost:8000</code></pre>

<p>
  To publish it with GitHub Pages, point Pages at the <code>/docs</code> folder of your default branch.
  After changing the library, rebuild the WebAssembly file and the screenshots:
</p>

<pre lang="sh"><code>rustup target add wasm32-unknown-unknown
# --remap-path-prefix keeps your home folder out of the published file
RUSTFLAGS="-C target-feature=+simd128 --remap-path-prefix=$HOME=~" cargo build -p peak-rust-web --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/peak_rust_web.wasm docs/peak.wasm
cargo run --release --example screenshots</code></pre>

<h2 id="how-it-works">How it works</h2>

<ul>
  <li><b>Immediate mode.</b> Your closure describes the UI each frame. Springs, focus and scroll offsets are kept by call site and freed when a widget stops being drawn.</li>
  <li><b>Own renderer.</b> Anti-aliased signed distance fields on the CPU, with continuous (squircle) corners. Glass blurs the pixels behind it, bends them at the rim and adds a specular edge.</li>
  <li><b>No wasted frames.</b> If the draw list matches the previous frame, nothing is rasterized. With nothing animating, the window sleeps.</li>
  <li><b>Small dependency tree.</b> The core depends on <code>fontdue</code>. The <code>window</code> feature (on by default) adds <code>winit</code>, <code>softbuffer</code> and <code>arboard</code>.</li>
  <li><b>Bring your own host.</b> Without <code>window</code>, feed events to a <code>Runtime</code>, call <code>frame</code> and copy the RGBA canvas wherever you like.</li>
</ul>

<h3>Measured</h3>

<p>One Windows 11 desktop, release build, one measurement each. Your numbers will differ.</p>

<table>
  <tr><th align="left">Example</th><th align="right">Private memory</th><th align="right">CPU while idle</th></tr>
  <tr><td><code>hello</code> (440×360)</td><td align="right">33 MB</td><td align="right">0%</td></tr>
  <tr><td><code>ai_chat</code> (560×700)</td><td align="right">34 MB</td><td align="right">0%</td></tr>
</table>

<p>
  Rendering is on the CPU, so cost grows with the animated area. At 1440×940 device pixels, each
  redraw of the animated glass home scene took about 24 ms on the same machine (it redraws 30 times
  a second). The chat, agent and feedback scenes took about 9 to 12 ms per redraw.
</p>

<h2 id="limitations">Limitations</h2>

<p>This is version 0.1. Expect the API to change.</p>

<ul>
  <li>Developed on Windows and tried in a Chromium browser. CI builds and tests macOS and Linux, but nobody has used the window on them by hand.</li>
  <li>No screen reader support (AccessKit), IME composition or right-to-left text.</li>
  <li>Text editing has no undo or redo.</li>
  <li>The web demo needs a physical keyboard for typing.</li>
  <li>Very large animated glass surfaces on high density displays are expensive without a GPU.</li>
</ul>

<h2>Project layout</h2>

<pre><code>src/            library: ui context, renderer, theme, components
examples/       gallery, ai_chat, hello, screenshots
tests/          headless interaction tests
web/            WebAssembly host for the showcase
docs/           front page, live demos, screenshots
assets/         icon and the Inter font</code></pre>

<h2>Author</h2>

<a href="https://x.com/IsaiahSrc">
  <img src="./assets/avatar.png" width="48" align="left" alt="Isaiah">
</a>

<p>
  <b>Isaiah</b> <img src="./assets/verified.png" width="16" alt="Blue checkmark"><br>
  <a href="https://x.com/IsaiahSrc">@IsaiahSrc</a>
</p>

<br clear="left">

<hr>

<p>
  Licensed under the <a href="./LICENSE">MIT License</a>. The bundled
  <a href="https://github.com/rsms/inter">Inter</a> typeface is licensed under the
  <a href="./assets/fonts/OFL.txt">SIL Open Font License 1.1</a>.
</p>
