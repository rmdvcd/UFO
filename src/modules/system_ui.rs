use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui::{Checkbox, RichText, ScrollArea, Ui};

use crate::module::{Module, ModuleCtx};

/// OS appearance and notification state as read from the system.
/// `None` means the setting could not be read on this machine.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OsState {
    pub dark: Option<bool>,
    pub notifications: Option<bool>,
    pub transparency: Option<bool>,
}

#[derive(Default)]
struct Shared {
    os: OsState,
    message: String,
}

enum Action {
    Dark(bool),
    Notifications(bool),
    Transparency(bool),
    Test,
    OpenSettings,
}

/// Notifications (Do Not Disturb, test toast, settings shortcut) and OS visual
/// settings (dark mode, transparency). Backed by the registry on Windows and
/// `gsettings` on GNOME-based Linux desktops.
pub struct SystemUi {
    shared: Arc<Mutex<Shared>>,
}

impl SystemUi {
    pub fn new() -> Self {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let poll = Arc::clone(&shared);
        std::thread::spawn(move || poll_forever(poll));
        Self { shared }
    }

    fn snapshot(&self) -> (OsState, String) {
        self.shared
            .lock()
            .map(|s| (s.os, s.message.clone()))
            .unwrap_or_default()
    }

    fn dispatch(&self, action: Action) {
        let shared = Arc::clone(&self.shared);
        match action {
            Action::Dark(on) => spawn_action(shared, move || platform::set_dark(on)),
            Action::Notifications(on) => spawn_action(shared, move || platform::set_notifications(on)),
            Action::Transparency(on) => spawn_action(shared, move || platform::set_transparency(on)),
            Action::Test => spawn_action(shared, platform::send_test_notification),
            Action::OpenSettings => spawn_action(shared, platform::open_settings),
        }
    }
}

fn poll_forever(shared: Arc<Mutex<Shared>>) {
    loop {
        let os = platform::read_os();
        if let Ok(mut s) = shared.lock() {
            s.os = os;
        }
        std::thread::sleep(Duration::from_secs(5));
    }
}

/// Runs a potentially slow OS call on a worker thread, then refreshes the state.
fn spawn_action<F>(shared: Arc<Mutex<Shared>>, action: F)
where
    F: FnOnce() -> Result<String, String> + Send + 'static,
{
    std::thread::spawn(move || {
        let message = match action() {
            Ok(m) => m,
            Err(e) => format!("Error: {e}"),
        };
        let os = platform::read_os();
        if let Ok(mut s) = shared.lock() {
            s.os = os;
            s.message = message;
        }
    });
}

/// Parses the `REG_DWORD` value from `reg query` output (e.g. `... 0x1`).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn parse_reg_dword(output: &str) -> Option<u32> {
    output
        .split_whitespace()
        .last()
        .and_then(|t| t.strip_prefix("0x"))
        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
}

#[cfg(windows)]
mod platform {
    use super::{parse_reg_dword, OsState};
    use crate::cmd;

    const PERSONALIZE: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    const NOTIFICATIONS: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";

    fn reg_get(key: &str, name: &str) -> Option<u32> {
        let out = cmd::run_capture("reg", &["query", key, "/v", name]).ok()?;
        parse_reg_dword(&out)
    }

    fn reg_set(key: &str, name: &str, value: u32) -> Result<(), String> {
        let v = value.to_string();
        cmd::run_capture("reg", &["add", key, "/v", name, "/t", "REG_DWORD", "/d", v.as_str(), "/f"])
            .map(|_| ())
    }

    pub fn read_os() -> OsState {
        OsState {
            // Absent AppsUseLightTheme means light mode.
            dark: Some(reg_get(PERSONALIZE, "AppsUseLightTheme").map_or(false, |v| v == 0)),
            // Absent toast switch means notifications are on.
            notifications: Some(
                reg_get(NOTIFICATIONS, "NOC_GLOBAL_SETTING_TOASTS_ENABLED").map_or(true, |v| v != 0),
            ),
            // Absent EnableTransparency defaults to on in Windows 10/11.
            transparency: Some(reg_get(PERSONALIZE, "EnableTransparency").map_or(true, |v| v != 0)),
        }
    }

    pub fn set_dark(on: bool) -> Result<String, String> {
        let v = if on { 0 } else { 1 };
        reg_set(PERSONALIZE, "AppsUseLightTheme", v)?;
        reg_set(PERSONALIZE, "SystemUsesLightTheme", v)?;
        Ok("Theme saved — some apps need a restart.".into())
    }

    pub fn set_notifications(on: bool) -> Result<String, String> {
        reg_set(NOTIFICATIONS, "NOC_GLOBAL_SETTING_TOASTS_ENABLED", on as u32)?;
        Ok(if on {
            "Banners enabled.".into()
        } else {
            "Do Not Disturb on (banners hidden).".into()
        })
    }

    pub fn set_transparency(on: bool) -> Result<String, String> {
        reg_set(PERSONALIZE, "EnableTransparency", on as u32)?;
        Ok("Transparency effects saved.".into())
    }

    pub fn send_test_notification() -> Result<String, String> {
        let script = "Add-Type -AssemblyName System.Windows.Forms; \
            $n = New-Object System.Windows.Forms.NotifyIcon; \
            $n.Icon = [System.Drawing.SystemIcons]::Information; \
            $n.Visible = $true; \
            $n.ShowBalloonTip(4000, 'UFO', 'Test notification', [System.Windows.Forms.ToolTipIcon]::Info); \
            Start-Sleep -Seconds 5; $n.Dispose()";
        cmd::run_capture("powershell", &["-NoProfile", "-Command", script])
            .map(|_| "Test notification sent.".to_string())
    }

    pub fn open_settings() -> Result<String, String> {
        cmd::spawn("explorer", &["ms-settings:notifications"]).map(|_| "Opened Settings.".into())
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::OsState;
    use crate::cmd;

    const INTERFACE: &str = "org.gnome.desktop.interface";
    const NOTIFICATIONS: &str = "org.gnome.desktop.notifications";

    fn get(schema: &str, key: &str) -> Option<String> {
        cmd::run_capture("gsettings", &["get", schema, key]).ok()
    }

    fn set(schema: &str, key: &str, value: &str) -> Result<String, String> {
        cmd::run_capture("gsettings", &["set", schema, key, value]).map(|_| "Saved.".to_string())
    }

    pub fn read_os() -> OsState {
        OsState {
            dark: get(INTERFACE, "color-scheme").map(|v| v.contains("prefer-dark")),
            notifications: get(NOTIFICATIONS, "show-banners").map(|v| v == "true"),
            transparency: None,
        }
    }

    pub fn set_dark(on: bool) -> Result<String, String> {
        let value = if on { "'prefer-dark'" } else { "'default'" };
        set(INTERFACE, "color-scheme", value).map(|_| "Theme updated.".into())
    }

    pub fn set_notifications(on: bool) -> Result<String, String> {
        set(NOTIFICATIONS, "show-banners", if on { "true" } else { "false" }).map(|_| {
            if on {
                "Banners enabled.".into()
            } else {
                "Do Not Disturb on (banners hidden).".into()
            }
        })
    }

    pub fn set_transparency(_on: bool) -> Result<String, String> {
        Err("Transparency is not configurable on GNOME.".into())
    }

    pub fn send_test_notification() -> Result<String, String> {
        cmd::run_capture("notify-send", &["-a", "UFO", "UFO", "Test notification"])
            .map(|_| "Test notification sent.".to_string())
    }

    pub fn open_settings() -> Result<String, String> {
        cmd::spawn("gnome-control-center", &["notifications"]).map(|_| "Opened Settings.".into())
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod platform {
    use super::OsState;

    pub fn read_os() -> OsState {
        OsState::default()
    }
    pub fn set_dark(_on: bool) -> Result<String, String> {
        Err("Not supported on this OS.".into())
    }
    pub fn set_notifications(_on: bool) -> Result<String, String> {
        Err("Not supported on this OS.".into())
    }
    pub fn set_transparency(_on: bool) -> Result<String, String> {
        Err("Not supported on this OS.".into())
    }
    pub fn send_test_notification() -> Result<String, String> {
        Err("Not supported on this OS.".into())
    }
    pub fn open_settings() -> Result<String, String> {
        Err("Not supported on this OS.".into())
    }
}

impl Module for SystemUi {
    fn id(&self) -> &'static str {
        "system"
    }

    fn title(&self) -> &'static str {
        "System & Alerts"
    }

    fn icon(&self) -> &'static str {
        "🔔"
    }

    fn render_collapsed(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let (os, _) = self.snapshot();
        ui.label(match os.notifications {
            Some(false) => "🔕 Do Not Disturb",
            _ => "🔔 alerts on",
        });
    }

    fn render_expanded(&mut self, ui: &mut Ui, _ctx: &mut ModuleCtx) {
        let (os, message) = self.snapshot();
        let mut action: Option<Action> = None;

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.label(RichText::new("Appearance").strong());
                let mut dark = os.dark.unwrap_or(false);
                if ui
                    .add_enabled(os.dark.is_some(), Checkbox::new(&mut dark, "Dark mode (apps & system)"))
                    .changed()
                {
                    action = Some(Action::Dark(dark));
                }
                let mut transparency = os.transparency.unwrap_or(false);
                if ui
                    .add_enabled(
                        os.transparency.is_some(),
                        Checkbox::new(&mut transparency, "Transparency effects"),
                    )
                    .changed()
                {
                    action = Some(Action::Transparency(transparency));
                }

                ui.separator();
                ui.label(RichText::new("Notifications").strong());
                let mut banners = os.notifications.unwrap_or(true);
                if ui
                    .add_enabled(
                        os.notifications.is_some(),
                        Checkbox::new(&mut banners, "Show banners (off = Do Not Disturb)"),
                    )
                    .changed()
                {
                    action = Some(Action::Notifications(banners));
                }
                ui.horizontal(|ui| {
                    if ui.button("Send test").clicked() {
                        action = Some(Action::Test);
                    }
                    if ui.button("Open settings").clicked() {
                        action = Some(Action::OpenSettings);
                    }
                });

                if os.dark.is_none() && os.notifications.is_none() {
                    ui.label(
                        RichText::new(
                            "These settings could not be read. Windows uses the registry; \
                             Linux needs a GNOME desktop with gsettings.",
                        )
                        .weak()
                        .small(),
                    );
                }
                if !message.is_empty() {
                    ui.label(RichText::new(message.as_str()).small());
                }
            });

        if let Some(action) = action {
            self.dispatch(action);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_reg_query_output() {
        let out = "\r\nHKEY_CURRENT_USER\\Software\\...\\Personalize\r\n    AppsUseLightTheme    REG_DWORD    0x1\r\n";
        assert_eq!(parse_reg_dword(out), Some(1));
    }

    #[test]
    fn rejects_unexpected_reg_output() {
        assert_eq!(parse_reg_dword("ERROR: The system was unable to find the specified registry key"), None);
    }
}
