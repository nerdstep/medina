//! The window and the tray icon that every app has.
//!
//! An app lives in the tray. Its window is built when someone opens it and destroyed when
//! they close it, which frees the webview's memory. What has to last lives in Rust.

use std::sync::{Mutex, PoisonError};

use anyhow::{Context, Result};
use tauri::{
    AppHandle, Manager, RunEvent, WebviewWindow, Wry,
    image::Image,
    menu::{IsMenuItem, Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
};

/// The label of the window that the tray icon opens.
pub const MAIN_WINDOW: &str = "main";
const TRAY: &str = "main";
/// What the app is started with to stay in the tray: at login, and after an update that
/// installed by itself.
pub const MINIMIZED_ARG: &str = "--minimized";
/// What it's started with to open its window anyway: after an update that someone installed
/// from the window of an app that was started in the tray.
pub const SHOW_ARG: &str = "--show";

/// Whether to open the window right away, from the app's arguments. The last one counts: an
/// update adds one to those that were there.
pub fn starts_open(args: impl IntoIterator<Item = String>) -> bool {
    let last = args.into_iter().filter(|a| a == MINIMIZED_ARG || a == SHOW_ARG).last();
    last.is_none_or(|a| a == SHOW_ARG)
}

pub fn is_open(app: &AppHandle) -> bool {
    app.get_webview_window(MAIN_WINDOW).is_some()
}

/// Opens the window, or brings it to the front. `build` makes it when there is none.
///
/// Safe to call from anywhere, an event handler included: the work is done on a thread of its
/// own. What goes wrong is printed.
pub fn show_main(
    app: &AppHandle,
    build: impl FnOnce(&AppHandle) -> tauri::Result<WebviewWindow> + Send + 'static,
) {
    in_background(app, move |app| {
        open_main(app, build).context("opening the window failed")?;
        Ok(())
    });
}

/// What [`show_main`] does, for an app with more to do once the window is there.
///
/// Not from the main thread or an event handler: on Windows, building a window there
/// deadlocks. [`in_background`] gets away from both.
///
/// `build` may leave the window hidden, to put it in place or color it first. It's shown here
/// either way.
pub fn open_main(
    app: &AppHandle,
    build: impl FnOnce(&AppHandle) -> tauri::Result<WebviewWindow>,
) -> tauri::Result<WebviewWindow> {
    /// Held while opening, so two quick clicks don't build two windows.
    static OPENING: Mutex<()> = Mutex::new(());
    let _opening = OPENING.lock().unwrap_or_else(PoisonError::into_inner);
    let window = match app.get_webview_window(MAIN_WINDOW) {
        Some(window) => window,
        None => build(app)?,
    };
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
    Ok(window)
}

/// The size a window was designed for, in logical pixels, or what the main screen has room for.
pub fn fit_screen(app: &AppHandle, wanted: (f64, f64)) -> (f64, f64) {
    /// The title bar, and a little space.
    const AROUND: f64 = 48.0;
    let Ok(Some(screen)) = app.primary_monitor() else { return wanted };
    let room = screen.work_area().size.to_logical::<f64>(screen.scale_factor());
    (wanted.0.min(room.width - AROUND), wanted.1.min(room.height - AROUND))
}

/// Does something away from the main thread, and prints what went wrong.
///
/// Menu and tray events arrive on the main thread. Other threads need that one to change the
/// tray or build a window, so it mustn't wait for them.
pub fn in_background(app: &AppHandle, act: impl FnOnce(&AppHandle) -> Result<()> + Send + 'static) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(e) = act(&app) {
            eprintln!("{e:#}");
        }
    });
}

/// Puts the app's icon in the tray, with a menu.
///
/// The menu starts with "Open `name`" and ends with "Quit `name`". The app's own items go in
/// `between`, separators included, and a click on one arrives in `on_item` with the item's id.
/// `open` is for "Open `name`" and for a left click on the icon: the app's way to call
/// [`show_main`]. The ids `open` and `quit` are taken.
pub fn setup_tray(
    app: &AppHandle,
    name: &str,
    between: &[&dyn IsMenuItem<Wry>],
    open: impl Fn(&AppHandle) + Send + Sync + 'static,
    on_item: impl Fn(&AppHandle, &str) + Send + Sync + 'static,
) -> tauri::Result<TrayIcon> {
    let open_item = MenuItem::with_id(app, "open", format!("Open {name}"), true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", format!("Quit {name}"), true, None::<&str>)?;
    let mut items: Vec<&dyn IsMenuItem<Wry>> = vec![&open_item];
    items.extend_from_slice(between);
    items.push(&quit_item);
    let menu = Menu::with_items(app, &items)?;
    let open = std::sync::Arc::new(open);
    let open_from_menu = open.clone();
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .tooltip(name)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "open" => open_from_menu(app),
            "quit" => app.exit(0),
            id => on_item(app, id),
        })
        .on_tray_icon_event(move |tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                open(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)
}

/// The tray icon that [`setup_tray`] made, to change its tooltip or its picture.
pub fn tray(app: &AppHandle) -> Option<TrayIcon> {
    app.tray_by_id(TRAY)
}

/// Keeps the app in the tray when its last window closes. For the start of the callback an
/// app gives to `run`.
///
/// Tauri asks to exit then, without a code. Quitting from the tray or the app's own menu comes
/// with one, and goes through.
pub fn stay_in_tray(event: &RunEvent) {
    if let RunEvent::ExitRequested { code: None, api, .. } = event {
        api.prevent_exit();
    }
}

/// The red of a dot that says something needs attention.
pub const ALERT: [u8; 3] = [0xe5, 0x48, 0x4d];

/// Where on the icon a dot goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    TopRight,
    BottomRight,
}

/// The icon with a soft-edged dot in a corner, ringed so it stands out against the icon. For
/// the tray icon, while there's something to see.
pub fn with_dot(icon: &Image<'_>, color: [u8; 3], corner: Corner) -> Image<'static> {
    /// The theme's dark background.
    const RING: [u8; 3] = [0x0b, 0x0d, 0x1a];
    let (width, height) = (icon.width(), icon.height());
    let mut rgba = icon.rgba().to_vec();
    let radius = width as f32 * 0.24;
    let ring = (width as f32 * 0.07).max(1.0);
    let center_x = width as f32 - radius - ring;
    let center_y = match corner {
        Corner::TopRight => radius + ring,
        Corner::BottomRight => height as f32 - radius - ring,
    };
    for y in 0..height {
        for x in 0..width {
            let distance = (x as f32 - center_x).hypot(y as f32 - center_y);
            let pixel = &mut rgba[((y * width + x) * 4) as usize..][..4];
            for (paint, radius) in [(RING, radius + ring), (color, radius)] {
                // How much of the pixel the disc covers.
                let alpha = (radius - distance + 0.5).clamp(0.0, 1.0);
                for c in 0..3 {
                    let (new, old) = (f32::from(paint[c]), f32::from(pixel[c]));
                    pixel[c] = (new * alpha + old * (1.0 - alpha)) as u8;
                }
                pixel[3] = (255.0 * alpha + f32::from(pixel[3]) * (1.0 - alpha)) as u8;
            }
        }
    }
    Image::new_owned(rgba, width, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_argument_says_how_to_start() {
        let open = |args: &[&str]| starts_open(args.iter().map(|a| a.to_string()));
        assert!(open(&["app.exe"]));
        assert!(!open(&["app.exe", "--minimized"]));
        assert!(open(&["app.exe", "--minimized", "--show"]));
        assert!(!open(&["app.exe", "--minimized", "--show", "--minimized"]));
    }

    const SIZE: u32 = 32;

    fn pixel(icon: &Image<'_>, x: u32, y: u32) -> [u8; 4] {
        let at = ((y * icon.width() + x) * 4) as usize;
        icon.rgba()[at..at + 4].try_into().unwrap()
    }

    #[test]
    fn a_dot_goes_in_its_corner_and_leaves_the_rest() {
        let clear = Image::new_owned(vec![0; (SIZE * SIZE * 4) as usize], SIZE, SIZE);
        let color = [1, 2, 3];
        // The dot's middle, 24% plus 7% of the width in from the edges.
        let (near, far) = (SIZE - 10, 9);

        let top = with_dot(&clear, color, Corner::TopRight);
        assert_eq!(pixel(&top, near, far), [1, 2, 3, 255]);
        assert_eq!(pixel(&top, near, near), [0, 0, 0, 0]);
        assert_eq!(pixel(&top, far, far), [0, 0, 0, 0]);

        let bottom = with_dot(&clear, color, Corner::BottomRight);
        assert_eq!(pixel(&bottom, near, near), [1, 2, 3, 255]);
        assert_eq!(pixel(&bottom, near, far), [0, 0, 0, 0]);
    }

    #[test]
    fn a_dot_has_a_ring_around_it() {
        let white = Image::new_owned(vec![255; (SIZE * SIZE * 4) as usize], SIZE, SIZE);
        let dotted = with_dot(&white, ALERT, Corner::TopRight);
        // Straight up from the dot's middle: the dot, then the ring, then the icon.
        assert_eq!(pixel(&dotted, SIZE - 10, 9), [0xe5, 0x48, 0x4d, 255]);
        assert_eq!(pixel(&dotted, SIZE - 10, 1), [0x0b, 0x0d, 0x1a, 255]);
        assert_eq!(pixel(&dotted, 2, SIZE - 2), [255, 255, 255, 255]);
    }
}
