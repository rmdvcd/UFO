# UFO

UFO is a desktop companion for developers on Windows and Linux, built with Rust and egui/eframe. It sits at the top-center of the screen as a small pill and expands on hover into a panel with developer tools. The idea comes from Nusa; the code is organized around a `Module` trait so each tool lives in its own file.

You can switch tools with the `‹ ›` buttons, the page dots, the arrow keys or the mouse wheel. The pin button keeps the panel open, and `Esc` closes it.

## Modules

| Module | Description |
|---|---|
| Clock | Date and time |
| System Monitor | CPU (total and per-core), memory, disks, network, top processes |
| Terminal | Runs one non-interactive shell command at a time on a background thread |
| Log Viewer | Tails the last 300 lines of a log file, refreshed once per second |
| Snippets | Saves, copies and deletes code or text snippets; stored in the app state file |
| Settings | Window width and expanded height, click-through, save, reset and quit |

## Run

```bash
cargo run --release
```

## Supported platforms

- Windows
- Linux (X11 and Wayland)

Built and tested with Rust/Cargo 1.100.1 on Windows 11: `cargo build --release`, `cargo test` (9 tests), `cargo fmt --check` and `cargo clippy --all-targets` pass. The included `Cargo.lock` pins transitive dependencies compatible with Rust 1.85.1 as well, so the same source can be built on Windows and Linux. If you regenerate the lockfile with an older Cargo, use `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo update` to select compatible versions.

On Debian/Ubuntu Linux, X11 also needs the system package `libxkbcommon-x11-0` (for example, `sudo apt install libxkbcommon-x11-0`). Wayland requires a running Wayland session.

## Architecture

```
src/
  main.rs        entry point and native window options (frameless, transparent, topmost)
  app.rs         App state machine: notch window, hover and animation, module host
  module.rs      Module trait and ModuleCtx (shared state and config passed to modules)
  config.rs      Config (JSON): window geometry, click-through, start module; width bounds
  state.rs       AppState (JSON): persisted per-user data (snippets, ...)
  paths.rs       data_dir(): common location of config.json and state.json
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

To add a tool, create `src/modules/my_tool.rs`, implement `Module`, and register it in `src/modules/mod.rs::build_modules()`.

## Known limitations

- Click-through (`config.click_through`) uses `ViewportCommand::MousePassthrough`. With a single window, enabling it also stops hover detection because the window no longer receives pointer events. The next step is a second invisible always-on-top hit-test window that toggles passthrough on the visible window.
- The terminal runs commands through a non-interactive `sh -c` or `cmd /C` runner. A real PTY via `portable-pty` is planned.
- Window centering uses `monitor_size` from egui. Some Wayland compositors do not provide it, and the window falls back to the default position.
