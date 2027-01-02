# UFO

UFO is a desktop companion for developers on Windows and Linux, built with Rust and egui/eframe. It sits at the top-center of the screen as a small pill and expands on hover into a panel with developer tools. The look and feel are inspired by Nusa: a pure-black notch flush with the top edge, rounded panel corners, a green status ring, a bottom icon dock with page dots and dark iOS-like cards. The code is organized around a `Module` trait so each tool lives in its own file.

You can switch tools with the bottom icon dock, the `‹ ›` buttons, the page dots, the arrow keys or the mouse wheel. The pin button keeps the panel open, and `Esc` closes it. The collapsed pill is 176×34 px and the expanded panel defaults to 460×440 px (both are flush with the top of the screen).

## Modules

| Module | Description |
|---|---|
| Clock | Date and time |
| System Monitor | CPU (total and per-core), memory, disks, network, top processes |
| Terminal | Runs one non-interactive shell command at a time on a background thread |
| Log Viewer | Tails the last 300 lines of a log file, refreshed once per second |
| Snippets | Saves, copies and deletes code or text snippets; stored in the app state file |
| Fans & RGB | Fan RPM and PWM (Linux, read-only), temperatures, static RGB color via OpenRGB CLI |
| GPU | Load, VRAM, temperature, power, clocks; NVIDIA power limit; AMD on Linux |
| Media Player | Playlist with play, pause, next, previous and volume (mp3, wav, flac, ogg) |
| Files | Folder browser with Quick Look for text, image thumbnails and metadata |
| Downloads | Concurrent HTTP(S) downloads with progress, cancel and copy URL |
| System & Alerts | Do Not Disturb, test notification, dark mode and transparency (Windows, GNOME) |
| Settings | Window width and expanded height, click-through, save, reset and quit |

## Interface

- **Notch chrome**: the window grows from the compact pill into the panel around the top-center of the screen, with all four corners rounded like Nusa's floating notch. The top bar holds the page title, the current time (`1:09PM` style), the green status ring and the pin toggle. A dark capsule dock with one vector icon per module (the active one tinted with its accent colour) sits above the page dots at the bottom, and `‹ ›` arrows sit in the side gutters.
- **Theme**: colours, typography and custom-painted controls live in `src/theme.rs`. The palette is pure black (`#000000`), dark surfaces (`#1C1C1E`/`#2C2C2E`/`#3A3A3C`), white and grey text, and iOS-dark accents (indigo, green, yellow, orange, blue, red).
- **Fonts**: at startup UFO loads the native UI font when available (`Segoe UI` / `Segoe UI Semibold` on Windows, DejaVu or Liberation on Linux) and falls back to egui's bundled fonts. Monospace output uses Cascadia Mono or Consolas when present.
- **Widgets**: cards, dashed empty states, rounded buttons, icon buttons, chips, progress bars, sliders, toggles, text fields and vector icons are painted by the theme instead of relying on default egui styling.
- **Module look**: Clock centers a large time and date; System Monitor uses stat cards and per-core bars; Terminal and Log Viewer use dark output cards; Snippets mimics Nusa's Notes page with a yellow `+` button and dashed empty card; Settings groups controls in dark cards.

Screenshots of the redesigned UI are in [`screenshots/`](screenshots/).

## Run

```bash
cargo run --release
```

## Supported platforms

- Windows
- Linux (X11 and Wayland)

Built and tested with Rust/Cargo 1.100.1 on Windows 11 (the Nusa-inspired redesign and its 2027-01-01 refinement were verified on Windows 11): `cargo build --release`, `cargo test` (9 tests), `cargo fmt --all -- --check` and `cargo clippy --all-targets` pass with no warnings. The included `Cargo.lock` pins transitive dependencies compatible with Rust 1.85.1 as well, so the same source can be built on Windows and Linux. If you regenerate the lockfile with an older Cargo, use `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo update` to select compatible versions.

On Debian/Ubuntu Linux, X11 also needs the system package `libxkbcommon-x11-0` (for example, `sudo apt install libxkbcommon-x11-0`). Wayland requires a running Wayland session.

## Architecture

```
src/
  main.rs        entry point and native window options (frameless, transparent, topmost)
  app.rs         App state machine: notch window, hover and animation, module host
  theme.rs       Nusa-inspired design system: palette, fonts, icons and custom widgets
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

### Limits of the new panels

Fan and RGB control, and GPU overclocking, depend on vendor drivers or tools. UFO shows fan speeds read-only, sets only a static RGB color through OpenRGB, and sets only the NVIDIA power limit. See AGENTE.md §8.1.
