//! Automatic updates from GitHub Releases.
//!
//! An app's Release workflow publishes signed installers and a `latest.json`. Their address
//! and the public key are in the app's tauri.conf.json (`plugins.updater`). An update is
//! downloaded in the background and checked against that key. What happens then is up to the
//! app, and to the person:
//!
//! - With its window open, the app shows that an update is ready, and the person chooses when
//!   to restart into it: [`install`].
//! - An app that mostly sits in the tray can also say when nobody would notice
//!   ([`Updates::unseen_unless`]). Then an update installs by itself and the app comes back
//!   in the tray.
//!
//! This is a connection the app makes by itself, so the person can turn it off
//! ([`Updates::set_auto`]). "Check for updates" still works then.

use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Manager, Wry, async_runtime, plugin::TauriPlugin};
use tauri_plugin_updater::UpdaterExt;

use crate::{
    desktop::{MINIMIZED_ARG, SHOW_ARG, starts_open},
    store,
};

const FILE: &str = "updates.json";
const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// How often to see whether a downloaded update can be installed unseen.
const TRY_EVERY: Duration = Duration::from_secs(60);
/// If one didn't work, trying it again at once would only restart the app over and over.
const RETRY_AFTER_MS: u64 = 24 * 3_600_000;

/// The plugin, for the app's `tauri::Builder`.
pub fn plugin() -> TauriPlugin<Wry, tauri_plugin_updater::Config> {
    tauri_plugin_updater::Builder::new().build()
}

/// Whether this copy was installed, and so may replace itself with a release. A build in a
/// project folder may not.
///
/// On Windows, the installer leaves its uninstaller next to the program. On macOS, an
/// installed copy is a release build inside an app bundle.
pub fn installed() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    if cfg!(windows) {
        exe.with_file_name("uninstall.exe").exists()
    } else {
        !cfg!(debug_assertions) && exe.components().any(|part| part.as_os_str() == "MacOS")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    auto: bool,
    /// The last version that was installed without asking, and when that began.
    tried: Option<(String, u64)>,
}

impl Default for Saved {
    fn default() -> Self {
        Self { auto: true, tried: None }
    }
}

impl Saved {
    fn may_try(&self, version: &str, now: u64) -> bool {
        self.tried
            .as_ref()
            .is_none_or(|(tried, at)| tried != version || now.saturating_sub(*at) >= RETRY_AFTER_MS)
    }
}

/// Downloaded, and checked against the public key.
struct Pending {
    version: String,
    /// What the release says about it, to install it from.
    release: Value,
    installer: Vec<u8>,
}

/// What the app does just before the installer ends it.
type BeforeExit = Box<dyn Fn(&AppHandle) + Send + Sync>;
/// How the app hears the version that's ready.
type OnReady = Box<dyn Fn(&AppHandle, &str) + Send + Sync>;
/// Whether someone would notice an update right now.
type Busy = Box<dyn Fn(&AppHandle) -> bool + Send + Sync>;

/// The app's updates. Made once, changed with the methods that take `self`, then given to
/// Tauri with `app.manage`.
pub struct Updates {
    available: bool,
    saved: Mutex<Saved>,
    /// Where the setting is kept, unless the app keeps it.
    file: Option<PathBuf>,
    first_check_after: Duration,
    pending: Mutex<Option<Pending>>,
    /// So the timer and "Check for updates" never download at the same time.
    checking: async_runtime::Mutex<()>,
    installing: AtomicBool,
    on_ready: Option<OnReady>,
    before_exit: Option<BeforeExit>,
    busy: Option<Busy>,
}

/// What a settings menu and an update bar show.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Info {
    /// Whether updates are automatic. Null if this copy can't update itself.
    pub auto: Option<bool>,
    /// The version that's ready to install.
    pub ready: Option<String>,
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

impl Updates {
    /// For an app that keeps the "update automatically" setting itself, and passes it in.
    /// `available` is whether this copy may update itself: see [`installed`].
    pub fn new(available: bool, auto: bool) -> Self {
        Self::with(available, Saved { auto, tried: None }, None)
    }

    /// Keeps the setting in `updates.json` in `folder`, the app's data folder.
    pub fn saved_in(available: bool, folder: &Path) -> Self {
        let file = folder.join(FILE);
        Self::with(available, store::load(&file), Some(file))
    }

    fn with(available: bool, saved: Saved, file: Option<PathBuf>) -> Self {
        Self {
            available,
            saved: Mutex::new(saved),
            file,
            first_check_after: Duration::from_secs(60),
            pending: Mutex::new(None),
            checking: async_runtime::Mutex::new(()),
            installing: AtomicBool::new(false),
            on_ready: None,
            before_exit: None,
            busy: None,
        }
    }

    /// How long after the app starts the first check is. A minute, unless this says otherwise:
    /// signing in keeps a computer busy enough.
    pub fn first_check_after(mut self, wait: Duration) -> Self {
        self.first_check_after = wait;
        self
    }

    /// Called with the version once an update has been downloaded, to tell an open window.
    pub fn on_ready(mut self, tell: impl Fn(&AppHandle, &str) + Send + Sync + 'static) -> Self {
        self.on_ready = Some(Box::new(tell));
        self
    }

    /// Called on Windows just before the installer ends the app: what a normal exit would do,
    /// such as saving where the window was. The tray icon is taken away afterwards. On macOS
    /// the app restarts through its normal exit instead.
    pub fn before_exit(mut self, act: impl Fn(&AppHandle) + Send + Sync + 'static) -> Self {
        self.before_exit = Some(Box::new(act));
        self
    }

    /// Lets a downloaded update install by itself while `busy` says no: while the window is
    /// closed and the app isn't in the middle of something. The app comes back in the tray.
    ///
    /// Only for an app made with [`Updates::saved_in`], and only on Windows. A version that was
    /// tried is remembered, and isn't tried again for a day, so one that fails can't restart
    /// the app over and over. On macOS the app can't be told to come back without its window,
    /// so there an update always waits for the person.
    pub fn unseen_unless(
        mut self,
        busy: impl Fn(&AppHandle) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.busy = Some(Box::new(busy));
        self
    }

    /// Whether this copy may update itself.
    pub fn available(&self) -> bool {
        self.available
    }

    /// Whether the app checks and downloads by itself.
    pub fn auto(&self) -> bool {
        self.saved.lock().unwrap().auto
    }

    pub fn set_auto(&self, on: bool) -> Result<()> {
        self.save(|saved| saved.auto = on)
    }

    /// The version that's downloaded and ready to install.
    pub fn ready(&self) -> Option<String> {
        self.pending.lock().unwrap().as_ref().map(|p| p.version.clone())
    }

    pub fn info(&self) -> Info {
        Info { auto: self.available.then(|| self.auto()), ready: self.ready() }
    }

    fn save(&self, change: impl FnOnce(&mut Saved)) -> Result<()> {
        let mut saved = self.saved.lock().unwrap();
        change(&mut saved);
        match &self.file {
            Some(file) => store::save(file, &*saved),
            None => Ok(()),
        }
    }
}

/// Starts the checks, if this copy can update itself. After `app.manage(updates)`.
pub fn start(app: &AppHandle) -> std::io::Result<()> {
    let updates = app.state::<Updates>();
    if !updates.available {
        return Ok(());
    }
    let first = updates.first_check_after;
    let app = app.clone();
    std::thread::Builder::new().name("updates".into()).spawn(move || {
        std::thread::sleep(first);
        loop {
            let updates = app.state::<Updates>();
            // Being offline is normal. The next check tries again.
            if updates.auto()
                && let Err(e) = async_runtime::block_on(check(&app))
            {
                eprintln!("checking for updates failed: {e:#}");
            }
            let mut left = CHECK_EVERY;
            while !left.is_zero() {
                if updates.auto()
                    && let Err(e) = install_unseen(&app)
                {
                    eprintln!("updating failed: {e:#}");
                }
                let waits = updates.busy.is_some() && updates.ready().is_some();
                let wait = if waits { TRY_EVERY.min(left) } else { left };
                std::thread::sleep(wait);
                left -= wait;
            }
        }
    })?;
    Ok(())
}

/// Checks for an update and downloads it. Returns the version that's ready to install.
///
/// A command that calls this is an `async fn` and awaits it. `block_on` panics on the thread a
/// command runs on, and the window then waits forever for an answer.
pub async fn check(app: &AppHandle) -> Result<Option<String>> {
    let updates = app.state::<Updates>();
    if !updates.available {
        bail!("This copy wasn’t installed, so it can’t update itself.");
    }
    let _checking = updates.checking.lock().await;
    let Some(update) = app.updater()?.check().await? else {
        return Ok(updates.ready());
    };
    // Another one may have come out since.
    if updates.ready().as_ref() != Some(&update.version) {
        // Checked against the public key as part of the download.
        let installer = update.download(|_, _| {}, || {}).await?;
        let version = update.version.clone();
        let pending = Pending { version: version.clone(), release: update.raw_json, installer };
        *updates.pending.lock().unwrap() = Some(pending);
        if let Some(tell) = &updates.on_ready {
            tell(app, &version);
        }
    }
    Ok(updates.ready())
}

/// Installs a downloaded update if nobody would notice.
fn install_unseen(app: &AppHandle) -> Result<()> {
    let updates = app.state::<Updates>();
    let (Some(busy), Some(_), true) = (&updates.busy, &updates.file, cfg!(windows)) else {
        return Ok(());
    };
    let Some(version) = updates.ready() else { return Ok(()) };
    if busy(app) || !updates.saved.lock().unwrap().may_try(&version, now_ms()) {
        return Ok(());
    }
    // Before it, since this process ends in the middle.
    updates.save(|saved| saved.tried = Some((version, now_ms())))?;
    install(app, false)
}

/// Installs the downloaded update and restarts into it, with the window `open` or in the tray.
///
/// On Windows the installer ends this process, inside this call, and starts the new version
/// with the same arguments, and one more if that's needed to open the window or not. On
/// macOS the app is replaced where it is and restarts through its normal exit, with the
/// arguments it had.
///
/// Blocks while the installer starts, so not from the main thread.
pub fn install(app: &AppHandle, open: bool) -> Result<()> {
    let updates = app.state::<Updates>();
    if updates.installing.swap(true, Ordering::Relaxed) {
        bail!("It’s already updating.");
    }
    let result = (|| {
        let pending = updates.pending.lock().unwrap();
        let Some(Pending { release, installer, .. }) = &*pending else {
            bail!("There’s no update to install.");
        };
        let opens = starts_open(std::env::args());
        let extra = (opens != open).then_some(if open { SHOW_ARG } else { MINIMIZED_ARG });
        let handle = app.clone();
        let updater = app
            .updater_builder()
            .installer_args(extra)
            .on_before_exit(move || {
                if let Some(act) = &handle.state::<Updates>().before_exit {
                    act(&handle);
                }
                handle.cleanup_before_exit(); // takes the tray icon away
            })
            .build()?;
        match updater.restore_update(release.clone())? {
            Some(update) => Ok(update.install(installer)?),
            None => bail!("It’s already up to date."),
        }
    })();
    updates.installing.store(false, Ordering::Relaxed);
    result?;
    // Windows never gets here.
    app.request_restart();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_that_failed_waits_a_day() {
        let mut saved: Saved = serde_json::from_str("{}").unwrap();
        assert!(saved.auto && saved.may_try("1.0.0", 0));
        saved.tried = Some(("1.0.0".into(), 1000));
        assert!(!saved.may_try("1.0.0", 2000));
        assert!(saved.may_try("1.0.0", 1000 + RETRY_AFTER_MS));
        assert!(saved.may_try("1.0.1", 2000), "a newer one may be the fix");
    }

    #[test]
    fn a_build_in_a_project_folder_stays_as_it_is() {
        assert!(!installed());
    }

    #[test]
    fn the_setting_is_kept_in_the_folder() {
        let folder = tempfile::tempdir().unwrap();
        let updates = Updates::saved_in(true, folder.path());
        assert_eq!(updates.info(), Info { auto: Some(true), ready: None });
        updates.set_auto(false).unwrap();
        assert!(!Updates::saved_in(true, folder.path()).auto());
        // The file ROCI has written since its first release.
        let saved = std::fs::read_to_string(folder.path().join(FILE)).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&saved).unwrap()["auto"], false);
    }

    #[test]
    fn a_copy_that_cant_update_says_so() {
        let updates = Updates::new(false, true);
        assert_eq!(updates.info(), Info { auto: None, ready: None });
        // The app keeps the setting, so there's no file to write.
        updates.set_auto(false).unwrap();
        assert!(!updates.auto());
    }
}
