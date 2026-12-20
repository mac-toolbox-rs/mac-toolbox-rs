# Playground: Run buttons for the website

The website (the repository [mac-toolbox-rs.github.io](https://github.com/mac-toolbox-rs/mac-toolbox-rs.github.io), checked out beside this one) runs its examples on an emulated Mac, and on this computer they can be edited and rebuilt. The tools are here because they build with this repository's crates and its `.cargo/config.toml`. The pieces:

| Piece | Where | What it does |
|---|---|---|
| Built examples | `build-examples.py` | Copies each example's source to the website's `examples/` and builds it for both processors into the website's `docs/run/<name>-<cpu>.dsk`, which the site publishes |
| Compile server | `server.py` | Takes a program's source, builds it with this repository's toolchain, and serves the program on a small HFS disk named "Run" |
| Run Launcher | `launcher/` | A 68k program (828 bytes of code) in the emulated Mac's Startup Items: it waits for the disk "Run" and starts the application on it |
| Emulator | `../../infinite-mac` | Our own copy of Infinite Mac: the system disks with the Run Launcher, and the page the docs embed. On the published site, its static build at `/emulator/` (`build-emulator.py`) |

The website's side is its `docs/assets/playground.js`: a page asks for a playground with

````markdown
<div class="mtb-playground" data-example="counter" data-title="Counter" data-cpu="m68k" markdown>

```rust
--8<-- "examples/counter.rs"
```

</div>
````

and gets the source, highlighted by Pygments like every other code block, a processor menu (68k on a Quadra 650 with System 7.5.3, or PowerPC on a Power Macintosh 9500 with System 7.5.3), a Run button and the Mac. `data-example` names the disks in `docs/run/`; `pymdownx.snippets` includes the website's copy of the source, so the page shows what was built. The website keeps copies so that it builds without this repository.

- **Read-only by default.** Run boots the example as `build-examples.py` built it. The site on GitHub Pages has no compile server, so nothing there can be edited.
- **Edit** appears only when a compile server answers (`/api/health`). It turns the block into an editor (a text area over a highlighted copy, with the same Pygments classes, so the colors match); Run then builds the edited source and boots that. The button then reads **Reset**, which brings the original back.

After a change to an example or to the framework, build the disks again and commit the website: `python3 playground/build-examples.py` (or `build-examples.py counter`; `--site` names another checkout of the website). A rebuilt disk always differs from the last one in its HFS dates, so only commit disks whose program changed.

## Running it on this computer

```bash
python3 playground/server.py                 # the compile server, http://127.0.0.1:8740
sh playground/launcher/build.sh              # the Run Launcher (once)
(cd ../mac-toolbox-rs.github.io && .venv/bin/mkdocs serve)   # the site, http://127.0.0.1:8000/
```

and our Infinite Mac at http://127.0.0.1:3127 (see "The emulator" below). Other addresses: in the browser's console,

```js
localStorage["mtb-playground"] = JSON.stringify({compile: "http://...", emulator: "http://..."})
```

## The compile server

`POST /api/compile` with `{"source": "...", "cpu": "m68k" | "ppc", "name": "Counter"}` writes the source to `template/src/main.rs` and runs `cargo rustc --release` in `template/`, a crate that depends on `mac-toolbox-core`, `-app` and `-gui` by path. It has its own workspace and target folder (`target/`), so the framework stays compiled: the first build of each processor takes a few seconds more, and after that a build compiles only the program (0.3 s to 4 s here; 68k with fat LTO, as `just build-gui-example-68k`). `--mac-name` names the application.

The answer is `{"ok", "log", "disk", "macbinary", "program", "cpu", "code_bytes", "seconds"}`; `log` is what cargo and rustc printed, without colors. `GET /runs/<id>/run.dsk` serves the disk with `Access-Control-Allow-Origin: *` and byte ranges, as the emulator's page, on another origin, reads it in pieces. The last 20 runs are kept in `runs/`.

Also `GET /api/health`, which the page asks to decide whether to show Edit.

The disk is made with hfsutils (`brew install hfsutils`), with `HOME` set to a scratch folder for each build: hfsutils keeps its current volume in `$HOME/.hcwd`.

**Limits, on purpose:** it listens on 127.0.0.1 only, builds one program at a time, accepts 256 KB of source and stops a build after 180 seconds. It runs the compiler on whatever it is sent, and a program can read files on this computer at compile time (`include_bytes!`), so it is not for other people as it stands.

## Hosting it later

What a hosted compile server needs:

- **The toolchain without this computer's folders.** The downloadable toolchain (github.com/mac-toolbox-rs/toolchain) is that: rustc with the targets built in, the standard library, the linkers and the C library, for Linux x86_64 and aarch64. The image would hold it, this repository's crates, and a `target/` folder built in advance for both processors, so that a request compiles one crate.
- **hfsutils, or a writer of its own.** An HFS volume with one file is a few hundred lines of Python; that would leave out a native dependency.
- **A sandbox.** The source is untrusted, and the compiler runs proc macros and reads files (`include_str!`). The Rust Playground runs each build in a Docker container with no network and with memory and time limits; it notes that its sandbox does not limit disk space. The Go Playground runs its sandbox under gVisor. Both are models for this one: no network, a read-only image apart from a small scratch folder, a memory and time limit, one build per container.
- **A cache of the framework's build**, so a request does not rebuild it: the `target/` folder in the image.

Options, roughly in order of effort:

| Option | How it fits | To watch |
|---|---|---|
| **Fly.io Machines** | A container image run as a Firecracker microVM; Fly's proxy starts a stopped Machine on a request and stops it when idle; billed per second | A cold start is a second or two; stopped Machines may be billed for their root filesystem |
| **Google Cloud Run** | A container, scaled to zero by default; requests may take up to 60 minutes (300 s by default) | CPU is only given while a request is being handled, so the build has to finish inside the request; cold starts |
| **A small VPS** (Hetzner, DigitalOcean) with Docker and gVisor | Always warm, so every build is the fast kind; full control of the sandbox | Running and patching a server; a fixed monthly cost |
| **AWS Lambda** (container image) | Scale to zero, per-request billing | 15-minute limit, a read-only file system apart from `/tmp`, and the image size limit to check against the toolchain's |

Whatever hosts it, the disks it serves need `Access-Control-Allow-Origin` and byte ranges, as `server.py` does, and the docs site needs the server's address (`window.MTB_PLAYGROUND`).

Not decided yet: whether a hosted server keeps the disks (a run's link that works later) or only streams them; limits per visitor; and whether the docs' own examples are served as built disks so that the site works without a compile server for unedited examples.

## The emulator

Our own Infinite Mac, the clone in `../../infinite-mac` (github.com/mihaip/infinite-mac, kept whole with its ROMs and system disks; see the library's AGENTS.md), on the branch `mac-toolbox-rs`, which is also on our fork [mac-toolbox-rs/infinite-mac](https://github.com/mac-toolbox-rs/infinite-mac). The branch changes these files:

- `src/defs/cdroms.ts`: a `disk_url` or `cdrom_url` on `http://127.0.0.1` or `http://localhost`, or on the emulator's own origin (the published site), is fetched whole and read from memory (a blob URL, in pieces with byte ranges). GitHub Pages compresses disk images and applies byte ranges to the compressed file, so the URL itself cannot be read in pieces there. Infinite Mac otherwise sends such URLs to its CD-ROM proxy, which takes only https addresses of the sites it knows ("Unexpected CD-ROM src URL").
- `src/defs/disks.ts` and `scripts/disks.py`: two system disks, "System 7.5.3 - Run" (68k; the Quadra 650) and "System 7.5.3 - PowerPC Run" (the Power Macintosh 9500). They are the System 7.5.3 disks with the Run Launcher as the only item in Startup Items (Stickies, there in the originals, would start after the launcher and cover the program). They are not in the home page's list; the embed finds them by name.
- `vite.config.ts`: the dev server also sends `Cross-Origin-Resource-Policy: cross-origin` (see "Cross-origin isolation" below), and `INFINITE_MAC_BASE` sets the build's base folder.
- `src/defs/run-def.ts`, `src/emulator/ui/ui.ts` and `public/emulator-service-worker.js`: a build for a subfolder reads its paths as if the subfolder were the root, finds the disk chunks under it, and registers its service worker from the subfolder's top, with the subfolder as its scope (GitHub Pages cannot send `Service-Worker-Allowed`).

The disks are made from Infinite Mac's own `Images/` by `make-run-disks.py`. Setting it up once:

```bash
sh playground/launcher/build.sh
python3 playground/make-run-disks.py              # writes ../infinite-mac/Images/System 7.5.3 (Run) HD.dsk and (PPC Run)
cd ../infinite-mac
npm install && uv sync
npm run import-disks minimal                      # chunks every "System" disk into Images/build, manifests in src/Data
npm run import-cd-roms placeholder
npm run import-library placeholder
npm run start                                     # http://localhost:3127
```

After a change to the launcher, only the two disks need importing again: `make-run-disks.py`, then `DEBUG_SYSTEM_FILTER=Run uv run scripts/import-disks.py` in `../infinite-mac`.

The program's disk is an 800K image, so Infinite Mac inserts it as a floppy, read-write. A run is a new emulator each time: the page replaces the frame.

**The embed's URL has no `screenSize`.** Without it `/embed` is the bare screen (no bezel, no Floppies, CD-ROMs or Macintosh Garden drawers, and with `infinite_hd=false` no second disk). The frame is 640 by 480, the machines' screen.

**Cross-origin isolation.** Infinite Mac needs `SharedArrayBuffer` for the screen and input. In a frame of a page that is not cross-origin isolated it has none, falls back to a service worker, and with the dev server that worker could not be registered: the frame stayed black (the Mac booted behind it). So:

- The website's `.docs/serve_cors.py`, a hook for `mkdocs serve` only, sends `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: credentialless` with every page (`credentialless` so the site's fonts and images from other sites still load), and `Access-Control-Allow-Origin: *` for the disks in `run/`.
- The frame has `allow="cross-origin-isolated"`.
- Infinite Mac's `vite.config.ts` (on the branch) sends `Cross-Origin-Resource-Policy: cross-origin`, which a cross-origin isolated page needs of a frame from another origin.

GitHub Pages cannot send these headers. A published site needs a host that can, or the coi-serviceworker approach (a service worker of the site's own that adds them); not tried.

**Infinite Mac's production build** (`npm run build`) is not usable locally as it is: its preview server is https with a self-signed certificate, and its worker reads the system disks' chunks from an R2 bucket ("Bucket not configured"). The dev server is what the playground uses on this computer.

## The emulator on the published site

`build-emulator.py` builds the branch with `INFINITE_MAC_BASE=/emulator/` and writes a static site to `../../mac-toolbox-rs-emulator`, the clone of [mac-toolbox-rs/emulator](https://github.com/mac-toolbox-rs/emulator), which GitHub Pages serves at https://mac-toolbox-rs.github.io/emulator/ (from `main`, as it is). It keeps only what the two Run machines need: the app as `embed.html` (GitHub Pages serves `/emulator/embed` from it), the emulator cores, the ROMs of the Quadra 650 and the Power Macintosh 9500, and the chunks of the two Run disks in `Disk/` (about 70 MB of the 99). Infinite Mac's server is not needed: the chunks are static files, and the example disks are on the same origin. After a change to the branch or the Run disks: run it, then commit and push that folder.

- **No cross-origin isolation there.** GitHub Pages sends no custom headers, so the page has no `SharedArrayBuffer` and Infinite Mac uses its fallback: input goes through the service worker. Tested in Chrome (headless, both machines, from the docs page's Run button): Counter opens and counts clicks. A click must last a little (pressed and released in the same instant, as Playwright's `click` does, it is lost).
- **Infinite Mac's statistics** (`/varz`, `/errorz`) fail there, which is harmless.
- **The browser pane of the Claude desktop app cannot register any service worker**, so input does not work in it on the published site; use a real browser.

**What has been run** (2026-12-19, the browser pane of the Claude desktop app, Chromium): Counter on both machines in the docs page's frame, started by the launcher and counting clicks (68k with fat LTO; PowerPC after the fix to the default button's outline, see below); an edited Counter ("Add Ten", adding 10 a click) built in 0.3 s and run on the Quadra 650; Silly Balls (PowerPC) on the Power Macintosh 9500; a compile error shown in the page.

**Found by the playground:** PowerPC Counter crashed at start-up. mac-toolbox-gui put the address of its default-button outline procedure (an `extern "pascal"` function) straight into the user item. On PowerPC the Dialog Manager calls a user item through the Mixed Mode Manager, which runs anything that is not a routine descriptor as 68k code, so it ran the function's transition vector as 68k instructions. `toolbox/mac.rs` now makes the descriptor once (`NewUserItemUPP`) on PowerPC; 68k is unchanged (Counter is 4,535 bytes before and after). Not tried: Safari and Firefox; the panic alert; a program that quits (the Finder comes back, with the disk "Run" on the desktop).

**Not done yet:** the program's console and exit status do not reach the page. The host agent (`rust-classic-mac-toolchain/agent`) talks over the modem port's SCC, which Basilisk II and SheepShaver do not emulate; Infinite Mac's Snow machines (the Plus to the IIx) do, so a Plus with System 3 or 6 could be a third machine, with the agent in the system disk and its serial port wired to the page.
