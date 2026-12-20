/* Run buttons for the docs: start an example on an emulated Mac (our Infinite Mac).

   A page asks for one around the example's code block:

     <div class="mtb-playground" data-example="counter" data-title="Counter" data-cpu="m68k" markdown>
     ```rust
     --8<-- "mac-toolbox-gui/examples/counter.rs"
     ```
     </div>

   By default the example is shown as it is, highlighted when the site was built, and Run
   starts the disk built in advance for it: run/<example>-<cpu>.dsk beside this site
   (playground/build-examples.py). A static site such as GitHub Pages can serve that.

   Editing needs the compile server (playground/server.py). The Edit button appears only
   when one answers: on a page served from this computer the server at 127.0.0.1:8740 is
   tried; elsewhere only one set with
     localStorage["mtb-playground"] = '{"compile": "...", "emulator": "..."}'
   SPDX-License-Identifier: MIT OR Apache-2.0 */
(function () {
  "use strict";

  const local = ["localhost", "127.0.0.1", "[::1]"].includes(location.hostname);
  const stored = (() => {
    try { return JSON.parse(localStorage.getItem("mtb-playground") || "{}"); } catch (e) { return {}; }
  })();
  const settings = Object.assign(
    // The emulator is not hosted anywhere yet: on another site, Run says so.
    { compile: local ? "http://127.0.0.1:8740" : null, emulator: local ? "http://127.0.0.1:3127" : null },
    window.MTB_PLAYGROUND || {},
    stored
  );

  /* The site's root, from this script's address (assets/playground.js). */
  const script = document.currentScript || document.querySelector('script[src*="playground.js"]');
  const siteRoot = new URL("..", script ? script.src : location.href);

  /* The Mac each processor runs on. The system disks are our Infinite Mac's copies with
     the Run Launcher in Startup Items (see playground/README.md). */
  const MACHINES = {
    m68k: { label: "68k · Quadra 650 · System 7.5.3", machine: "Quadra 650", disk: "System 7.5.3 - Run" },
    ppc: { label: "PowerPC · Power Mac 9500 · System 7.5.3", machine: "Power Macintosh 9500", disk: "System 7.5.3 - PowerPC Run" },
  };

  let compileServer;   // a promise: whether the compile server answers
  function compileServerAnswers() {
    if (!settings.compile) return Promise.resolve(false);
    compileServer = compileServer || fetch(`${settings.compile}/api/health`, { cache: "no-store" })
      .then((res) => res.ok, () => false);
    return compileServer;
  }

  function el(tag, attrs, ...children) {
    const node = document.createElement(tag);
    for (const [k, v] of Object.entries(attrs || {})) {
      if (k === "class") node.className = v;
      else if (k.startsWith("on")) node.addEventListener(k.slice(2), v);
      else node.setAttribute(k, v);
    }
    for (const child of children) node.append(child);
    return node;
  }

  /* ---- Highlighting for the editor: Rust, with the classes Pygments gives it, so the
     theme colors the editor as it colors the code blocks built with the site. ---- */
  const KEYWORDS = new Set(("as async await break const continue crate dyn else enum extern fn for if impl in " +
    "loop match mod move mut pub ref return static struct super trait type unsafe use where while").split(" "));
  const TYPES = new Set("bool char str u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64".split(" "));
  const TOKEN = new RegExp([
    String.raw`(\/\/[!/][^\n]*)`,                            // 1 doc comment
    String.raw`(\/\/[^\n]*)`,                                // 2 comment
    String.raw`(\/\*[\s\S]*?(?:\*\/|$))`,                    // 3 block comment
    String.raw`(#!?\[[^\]\n]*\]?)`,                         // 4 attribute
    String.raw`(b?r(#*)"[\s\S]*?(?:"\6|$))`,                 // 5 raw string (6: its #s)
    String.raw`(b?"(?:[^"\\]|\\[\s\S])*(?:"|$))`,            // 7 string
    String.raw`(b?'(?:[^'\\\n]|\\[^\n]{1,10})')`,            // 8 character
    String.raw`('[A-Za-z_]\w*)`,                             // 9 lifetime
    String.raw`(\b(?:0x[\da-fA-F_]+|0b[01_]+|\d[\d_]*(?:\.\d[\d_]*)?)(?:[iu](?:8|16|32|64|128|size)|f32|f64)?\b)`, // 10 number
    String.raw`([A-Za-z_]\w*!)`,                             // 11 macro
    String.raw`([A-Za-z_]\w*)`,                              // 12 name
    String.raw`([-+*/%=<>!&|^?.~]+)`,                        // 13 operator
    String.raw`([()[\]{},;:])`,                              // 14 punctuation
  ].join("|"), "g");

  function escapeHtml(text) {
    return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  }

  function highlight(source) {
    let out = "", last = 0, previous = "";
    for (const m of source.matchAll(TOKEN)) {
      out += escapeHtml(source.slice(last, m.index));
      last = m.index + m[0].length;
      let cls;
      if (m[1]) cls = "sd";
      else if (m[2]) cls = "c1";
      else if (m[3]) cls = "cm";
      else if (m[4]) cls = "cp";
      else if (m[5] || m[7]) cls = "s";
      else if (m[8]) cls = "sc";
      else if (m[9]) cls = "nl";
      else if (m[10]) cls = "mi";
      else if (m[11]) cls = "fm";
      else if (m[12]) {
        const word = m[12];
        if (word === "let") cls = "kd";
        else if (word === "true" || word === "false") cls = "kc";
        else if (word === "self" || word === "Self") cls = "bp";
        else if (KEYWORDS.has(word)) cls = "k";
        else if (TYPES.has(word)) cls = "kt";
        else if (previous === "fn") cls = "nf";
        else if (["struct", "enum", "trait", "impl", "type"].includes(previous)) cls = "nc";
        else cls = "n";
      } else if (m[13]) cls = "o";
      else cls = "p";
      previous = m[12] || "";   // the word before a name: `fn new`, `struct Counter`
      out += `<span class="${cls}">${escapeHtml(m[0])}</span>`;
    }
    return out + escapeHtml(source.slice(last));
  }

  /* A textarea over a highlighted copy of its text: the text is drawn by the copy, the
     caret and the selection by the textarea. */
  function makeEditor(source, title, onRun) {
    const code = el("code");
    const shown = el("pre", { "aria-hidden": "true" }, code);
    const area = el("textarea", { spellcheck: "false", autocapitalize: "off", autocomplete: "off", "aria-label": `Source of ${title}` });
    const editor = el("div", { class: "mtb-pg-editor highlight" }, shown, area);
    const update = () => { code.innerHTML = highlight(area.value) + "\n"; };
    area.value = source;
    update();
    area.addEventListener("input", update);
    area.addEventListener("keydown", (e) => {
      if (e.key === "Tab" && !e.shiftKey) {
        e.preventDefault();
        area.setRangeText("    ", area.selectionStart, area.selectionEnd, "end");
        update();
      } else if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
        e.preventDefault();
        onRun();
      }
    });
    return { node: editor, area, get value() { return area.value; } };
  }

  function emulatorUrl(spec, diskUrl) {
    const params = new URLSearchParams({ machine: spec.machine, disk: spec.disk, infinite_hd: "false", disk_url: diskUrl });
    return `${settings.emulator}/embed?${params}`;
  }

  function setup(box) {
    box.dataset.ready = "1";
    const name = box.dataset.example;
    const title = box.dataset.title || name;
    const block = box.querySelector(".highlight");
    const original = block ? block.querySelector("code").textContent.replace(/\n$/, "") : "";

    const status = el("span", { class: "mtb-pg-status" });
    const log = el("pre", { class: "mtb-pg-log", hidden: "" });
    const screen = el("div", { class: "mtb-pg-screen", hidden: "" });
    const cpu = el("select", { "aria-label": "Processor and machine" });
    for (const [key, spec] of Object.entries(MACHINES)) cpu.append(el("option", { value: key }, spec.label));
    cpu.value = box.dataset.cpu || "m68k";
    const run = el("button", { class: "md-button md-button--primary", type: "button" }, "▶ Run");
    const edit = el("button", { class: "md-button", type: "button", hidden: "" }, "Edit");
    let editor = null;

    function start(diskUrl, note) {
      const spec = MACHINES[cpu.value];
      screen.hidden = false;
      screen.replaceChildren(el("iframe", {
        src: emulatorUrl(spec, diskUrl),
        allow: "cross-origin-isolated", title: `${title} on a ${spec.machine}`,
      }));
      status.textContent = `${note} Starting a ${spec.machine}: the program opens by itself once the system has started.`;
    }

    async function runEdited() {
      status.textContent = "Compiling…";
      log.hidden = true;
      const started = performance.now();
      let result;
      try {
        const res = await fetch(`${settings.compile}/api/compile`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ source: editor.value, cpu: cpu.value, name: title }),
        });
        result = await res.json();
      } catch (error) {
        status.textContent = `The compile server at ${settings.compile} did not answer. Start it with: python3 playground/server.py`;
        return;
      }
      if (result.log && result.log.trim()) {
        log.textContent = result.log;
        log.hidden = false;
      }
      if (!result.ok) {
        status.textContent = "The build failed: see the compiler's messages.";
        return;
      }
      const ms = Math.round(performance.now() - started);
      start(settings.compile + result.disk, `Built ${result.program}: ${result.code_bytes.toLocaleString()} bytes, in ${ms} ms.`);
    }

    run.addEventListener("click", async () => {
      if (!settings.emulator) {
        status.textContent = "The emulator is not hosted for this site yet: serve the docs on your own computer to run the examples (playground/README.md).";
        return;
      }
      run.disabled = true;
      try {
        if (editor) await runEdited();
        else start(new URL(`run/${name}-${cpu.value}.dsk`, siteRoot).href, `${title}, as built for this site.`);
      } finally {
        run.disabled = false;
      }
    });

    edit.addEventListener("click", () => {
      if (editor) {           // back to the example as published
        editor.node.replaceWith(block);
        editor = null;
        edit.textContent = "Edit";
        log.hidden = true;
        return;
      }
      editor = makeEditor(original, title, () => run.click());
      block.replaceWith(editor.node);
      edit.textContent = "Reset";
      editor.area.focus();
    });

    box.insertBefore(el("div", { class: "mtb-pg-bar" }, el("strong", {}, title), cpu, run, edit), box.firstChild);
    box.append(status, log, screen);
    compileServerAnswers().then((ok) => { if (ok && block) edit.hidden = false; });
  }

  function init() {
    document.querySelectorAll(".mtb-playground:not([data-ready])").forEach(setup);
  }

  if (window.document$) window.document$.subscribe(init);
  else if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init);
  else init();
})();
