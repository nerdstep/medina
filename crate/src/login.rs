//! "Start at login", through Tauri's autostart plugin.

use anyhow::{Context, Result};
use tauri::{AppHandle, Wry, plugin::TauriPlugin};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

/// What the app is started with at login, so it knows to stay in the tray.
pub const MINIMIZED_ARG: &str = "--minimized";

/// The plugin, for the app's `tauri::Builder`. It starts the app with [`MINIMIZED_ARG`].
pub fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![MINIMIZED_ARG]))
}

/// Whether the app starts at login. Read from the system each time: its own settings can
/// change it too.
pub fn is_on(app: &AppHandle) -> Result<bool> {
    app.autolaunch().is_enabled().context("reading start at login failed")
}

/// Turns it on or off, and says what's really set afterwards.
pub fn set(app: &AppHandle, on: bool) -> Result<bool> {
    let autolaunch = app.autolaunch();
    if on { autolaunch.enable() } else { autolaunch.disable() }
        .context("changing start at login failed")?;
    is_on(app)
}
