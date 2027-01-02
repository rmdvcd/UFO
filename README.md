# UFO

UFO is a **Dynamic-Island style** desktop companion for developers on **Windows and Linux**, written in
**Rust + egui/eframe**. It lives as a small pill at the top-center of the screen and expands
on hover to reveal developer tools. Inspired by *Nusa*, but rebuilt around a developer-tool
focus and a clean, extensible module architecture.

## Features

- 🪟 Floating, frameless, always-on-top, transparent **notch** (top-center)
- 🖱️ Hover-to-expand / move-away-to-collapse with smooth animation
- 🧩 Pluggable **module system** (`Module` trait) — add a tool by implementing one trait
- 💾 **Local-first**: everything is stored on disk as JSON, no accounts, no telemetry
- ⌨️ Switch tools with the `‹ ›` buttons, the page dots, arrow keys, or the mouse wheel

## Built-in modules

| Module            | What it does                                                        |
| ----------------- | ------------------------------------------------------------------- |
| 🕒 Clock           | Date / time                                                         |
| 📊 System Monitor  | CPU (global + per-core), memory, disks, network, top processes      |
| ⌨ Terminal        | Non-interactive shell command runner (threaded, non-blocking)      |
| 📜 Log Viewer      | Tail any log file (1 s refresh)                                     |
| 📋 Snippets        | Save / copy / delete code & text snippets (persisted)              |
| 🌀 Fans & RGB      | Fan RPM / PWM (Linux hwmon, read-only), temperatures, RGB via OpenRGB CLI |
| 🎮 GPU             | Load, VRAM, temp, power, clocks; NVIDIA power limit; AMD on Linux (sysfs)  |
| 🎵 Media Player    | Playlist with play / pause / next / prev, volume (mp3, wav, flac, ogg)     |
| 🗂 Files           | Folder browser with Quick Look (text, image thumbnails, metadata)          |
| ⬇ Downloads       | Multi-job HTTP(S) download manager with progress, cancel, copy URL          |
| 🔔 System & Alerts | Do Not Disturb, test notification, dark mode, transparency (Win / GNOME)   |
| ⚙ Settings         | Width, expanded height, click-through, save / reset / quit         |

## Run

```bash
cargo run --release
```

## Supported platforms

- Windows
- Linux (X11 and Wayland)

Verified with Rust/Cargo 1.85.1. The included `Cargo.lock` pins transitive dependencies
compatible with that toolchain, so the same source can be built on Windows and Linux.
If you regenerate the lockfile with an older Cargo, use
`CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo update` to select compatible versions.

On Debian/Ubuntu Linux, X11 also needs the system package `libxkbcommon-x11-0` (for example,
`sudo apt install libxkbcommon-x11-0`). Wayland requires a running Wayland session.

## Architecture

```
src/
  main.rs        entry point + native window options (frameless, transparent, topmost)
  app.rs         App state machine: notch window, hover/animation, module host
  module.rs      Module trait + ModuleCtx (shared state/config passed to modules)
  config.rs      Config (JSON) — window geometry, click-through, start module
  state.rs       AppState (JSON) — persisted per-user data (snippets, ...)
  modules/       one file per module; build_modules() wires them up
```

Each module implements:

```rust
pub trait Module {
    fn id(&self) -> &'static str;
    fn title(&self) -> &'static str;
    fn icon(&self) -> &'static str { "•" }
    fn update(&mut self, dt: f32, ctx: &mut ModuleCtx) {}
    fn render_collapsed(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx);
    fn render_expanded(&mut self, ui: &mut Ui, ctx: &mut ModuleCtx);
}
```

To add a tool: create `src/modules/my_tool.rs`, implement `Module`, and register it in
`src/modules/mod.rs::build_modules()`.

## Known limitations / next steps

- **Click-through** (`config.click_through`) is wired via `ViewportCommand::MousePassthrough`
  but, with a single window, enabling it also disables hover detection (deadlock). The
  production approach is a second, invisible always-on-top "hit-test" window that toggles
  passthrough on the visible window. This is the recommended next extension.
- **Interactive terminal** uses a non-interactive `sh -c` / `cmd /C` runner. Replacing it
  with a real PTY (`portable-pty`) is planned.
- Window positioning uses `monitor_size` from egui; on some Wayland compositors this may be
  unavailable (falls back to the default position).
