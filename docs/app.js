// Hosts the WebAssembly demos: forwards events, drives frames, copies pixels.
"use strict";

(() => {
  // Same order as KEYS in web/src/lib.rs.
  const KEY = {
    Enter: 0, NewLine: 1, Backspace: 2, Delete: 3, ArrowLeft: 4, ArrowRight: 5,
    ArrowUp: 6, ArrowDown: 7, Home: 8, End: 9, Tab: 10, BackTab: 11, Escape: 12,
    Space: 13, SelectAll: 14, Copy: 15, Cut: 16, WordLeft: 17, WordRight: 18,
    DeleteWordBack: 19, DeleteWordForward: 20, SelectLeft: 21, SelectRight: 22,
    SelectHome: 23, SelectEnd: 24,
  };
  // The renderer works on the CPU, so very large canvases are drawn at a lower density.
  const PIXEL_BUDGET = 1_400_000;
  const root = document.documentElement;
  const toggle = document.getElementById("theme");
  const motion = document.getElementById("motion");
  // With motion off, demos still finish responding to you, then hold still.
  let playing = !window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const SETTLE_MS = 7000;
  const demos = [];
  let wasm = null;

  const dark = () => root.dataset.theme !== "light";

  function setTheme(theme) {
    root.dataset.theme = theme;
    toggle.textContent = theme === "light" ? "Dark" : "Light";
    for (const demo of demos) {
      wasm.pr_theme(demo.id, dark() ? 1 : 0);
      wake(demo);
    }
  }

  try {
    const saved = localStorage.getItem("peak-theme");
    if (saved === "light" || saved === "dark") setTheme(saved);
  } catch { /* storage can be blocked */ }

  toggle.addEventListener("click", () => {
    const next = dark() ? "light" : "dark";
    setTheme(next);
    try { localStorage.setItem("peak-theme", next); } catch { /* ignore */ }
  });

  function wake(demo) {
    demo.pending = true;
    demo.until = performance.now() + SETTLE_MS;
  }

  const labelMotion = () => {
    motion.textContent = playing ? "Pause motion" : "Play motion";
  };
  labelMotion();
  motion.addEventListener("click", () => {
    playing = !playing;
    labelMotion();
    demos.forEach(wake);
  });

  function resize(demo) {
    const canvas = demo.canvas;
    const width = canvas.clientWidth;
    if (!width) return;
    const height = demo.height;
    const wanted = Math.min(window.devicePixelRatio || 1, 2);
    const scale = Math.max(1, Math.min(wanted, Math.sqrt(PIXEL_BUDGET / (width * height))));
    canvas.style.height = `${height + 2}px`; // plus the border
    wasm.pr_resize(demo.id, width, height, scale);
    wake(demo);
  }

  function draw(demo, dt) {
    const flags = wasm.pr_frame(demo.id, dt);
    const redrawn = (flags & 1) !== 0;
    demo.pending = (flags & 2) !== 0;
    demo.canvas.style.cursor = flags & 4 ? "pointer" : flags & 8 ? "text" : "default";

    if (redrawn) {
      const w = wasm.pr_pixel_width(demo.id);
      const h = wasm.pr_pixel_height(demo.id);
      if (demo.canvas.width !== w || demo.canvas.height !== h) {
        demo.canvas.width = w;
        demo.canvas.height = h;
      }
      // Memory can grow between frames, so take a fresh view every time.
      const bytes = new Uint8ClampedArray(wasm.memory.buffer, wasm.pr_pixels(demo.id), w * h * 4);
      demo.context.putImageData(new ImageData(bytes, w, h), 0, 0);
    }
    if (flags & 16 && navigator.clipboard) {
      const bytes = new Uint8Array(wasm.memory.buffer, wasm.pr_copied_ptr(demo.id), wasm.pr_copied_len(demo.id));
      navigator.clipboard.writeText(new TextDecoder().decode(bytes)).catch(() => {});
    }
    if (!demo.fixed) {
      const content = Math.ceil(wasm.pr_content_height(demo.id));
      if (content > 0 && Math.abs(content - demo.height) > 1) {
        demo.height = content;
        resize(demo);
      }
    }
  }

  function listen(demo) {
    const canvas = demo.canvas;
    const send = (kind, event) => {
      const box = canvas.getBoundingClientRect();
      wasm.pr_pointer(demo.id, kind, event.clientX - box.left - 1, event.clientY - box.top - 1);
      wake(demo);
    };
    canvas.addEventListener("pointermove", (e) => send(0, e));
    canvas.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      canvas.focus({ preventScroll: true });
      canvas.setPointerCapture(e.pointerId);
      send(1, e);
    });
    canvas.addEventListener("pointerup", (e) => {
      if (e.button !== 0) return;
      send(2, e);
      if (e.pointerType === "touch") send(3, e);
    });
    canvas.addEventListener("pointerleave", (e) => send(3, e));
    // A touch that turns into a page scroll must not press anything.
    canvas.addEventListener("pointercancel", (e) => send(4, e));

    // Scroll the demo only once it has focus, so it never traps the page.
    if (canvas.hasAttribute("data-wheel")) {
      canvas.addEventListener("wheel", (e) => {
        if (document.activeElement !== canvas) return;
        e.preventDefault();
        wasm.pr_scroll(demo.id, e.deltaMode === 1 ? e.deltaY * 40 : e.deltaY);
        wake(demo);
      }, { passive: false });
    }

    canvas.addEventListener("keydown", (e) => {
      if (e.key === "Escape") { canvas.blur(); return; }
      // AltGr reports Ctrl and Alt together and must still type its character.
      const command = (e.ctrlKey || e.metaKey) && !e.altKey;
      const word = (e.ctrlKey || e.altKey) && !(e.ctrlKey && e.altKey);
      const shifted = {
        ArrowLeft: KEY.SelectLeft, ArrowRight: KEY.SelectRight,
        Home: KEY.SelectHome, End: KEY.SelectEnd,
      };
      const worded = {
        ArrowLeft: KEY.WordLeft, ArrowRight: KEY.WordRight,
        Backspace: KEY.DeleteWordBack, Delete: KEY.DeleteWordForward,
      };
      let key = null;
      if (e.shiftKey && e.key in shifted) {
        key = shifted[e.key];
      } else if (word && e.key in worded) {
        key = worded[e.key];
      } else if (command) {
        const letter = e.key.toLowerCase();
        if (letter === "a") key = KEY.SelectAll;
        else if (letter === "c") key = KEY.Copy;
        else if (letter === "x") key = KEY.Cut;
        else return; // leave paste and browser shortcuts alone
      } else if (e.key === "Enter") {
        key = e.shiftKey ? KEY.NewLine : KEY.Enter;
      } else if (e.key === "Tab") {
        key = e.shiftKey ? KEY.BackTab : KEY.Tab;
      } else if (e.key === " ") {
        wasm.pr_key(demo.id, KEY.Space);
        wasm.pr_char(demo.id, 32);
      } else if ([...e.key].length === 1) {
        wasm.pr_char(demo.id, e.key.codePointAt(0));
      } else if (e.key in KEY) {
        key = KEY[e.key];
      } else {
        return;
      }
      if (key !== null) wasm.pr_key(demo.id, key);
      e.preventDefault();
      wake(demo);
    });

    canvas.addEventListener("paste", (e) => {
      const text = e.clipboardData.getData("text").slice(0, 2000);
      for (const c of text) {
        if (c === "\n") wasm.pr_key(demo.id, KEY.NewLine);
        else wasm.pr_char(demo.id, c.codePointAt(0));
      }
      e.preventDefault();
      wake(demo);
    });
  }

  // Moving the window to another screen can change the pixel density.
  function watchDensity() {
    const query = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
    query.addEventListener("change", () => {
      demos.forEach(resize);
      watchDensity();
    }, { once: true });
  }

  function start() {
    watchDensity();
    const visible = new IntersectionObserver((entries) => {
      for (const entry of entries) {
        const demo = demos.find((d) => d.canvas === entry.target);
        demo.visible = entry.isIntersecting;
        if (demo.visible) wake(demo);
      }
    }, { rootMargin: "100px" });
    const sizes = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const demo = demos.find((d) => d.canvas === entry.target);
        if (demo.width !== demo.canvas.clientWidth) {
          demo.width = demo.canvas.clientWidth;
          resize(demo);
        }
      }
    });

    for (const canvas of document.querySelectorAll("canvas[data-scene]")) {
      const scene = Number(canvas.dataset.scene);
      const fixed = wasm.pr_fixed_height(scene);
      const demo = {
        canvas,
        context: canvas.getContext("2d"),
        id: wasm.pr_create(scene, dark() ? 1 : 0),
        fixed: fixed > 0,
        height: fixed || 420,
        width: 0,
        visible: false,
        pending: true,
        until: 0,
      };
      demos.push(demo);
      listen(demo);
      visible.observe(canvas);
      sizes.observe(canvas);
    }

    let last = performance.now();
    const tick = (now) => {
      const dt = Math.min((now - last) / 1000, 0.05);
      last = now;
      for (const demo of demos) {
        if (!demo.visible || !demo.pending || !demo.width) continue;
        if (!playing && now > demo.until) continue;
        draw(demo, dt);
      }
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  }

  fetch("peak.wasm")
    .then((response) => {
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      return response.arrayBuffer();
    })
    .then((bytes) => WebAssembly.instantiate(bytes, {}))
    .then(({ instance }) => {
      wasm = instance.exports;
      start();
    })
    .catch((error) => {
      const note = document.getElementById("error");
      note.hidden = false;
      note.textContent = `The live demos could not start: ${error.message}. Serve this folder over HTTP rather than opening the file directly.`;
    });
})();
