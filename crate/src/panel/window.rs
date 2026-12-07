//! The panel's window: behind all others, never active, kept on the desktop, and on a thread of
//! its own with a message loop.
//!
//! This began as ROCI's overlay and Tycho's panel, which were copies of each other.

use std::{
    mem::size_of,
    ptr::{null, null_mut},
    sync::{Arc, Mutex, PoisonError, mpsc::channel},
    thread::JoinHandle,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM},
    Graphics::Gdi::{AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION},
    System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::{
        Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
        Controls::WM_MOUSELEAVE,
        HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow,
            SetThreadDpiAwarenessContext,
        },
        Input::KeyboardAndMouse::{
            HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey,
            TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, UnregisterHotKey,
        },
        WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
            EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART,
            FindWindowExW, FindWindowW, GA_ROOT, GW_HWNDPREV, GetAncestor, GetClassNameW,
            GetMessageW, GetWindow, GetWindowRect, HWND_NOTOPMOST, HWND_TOPMOST, IDC_ARROW,
            IDC_HAND, IsWindowVisible, KillTimer, LoadCursorW, MSG, PostThreadMessageW,
            RegisterClassW, SPI_GETCLIENTAREAANIMATION, SPI_GETWORKAREA, SW_SHOWNOACTIVATE,
            SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetCursor, SetTimer,
            SetWindowPos, ShowWindow, SystemParametersInfoW, ULW_ALPHA, UpdateLayeredWindow,
            WINEVENT_OUTOFCONTEXT, WM_APP, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_HOTKEY,
            WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_QUIT, WM_SETTINGCHANGE, WM_TIMER,
            WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
            WS_POPUP, WindowFromPoint,
        },
    },
};

use super::{
    ORDER, ScreenCorner,
    card::{Card, WIDTH},
    dock::{self, Rect},
};

/// How often it looks where the panels before it are, and whether it's still where it should be.
const LOOK_EVERY_MS: u32 = 2000;
/// How long it stays in front after the hotkey, unless the pointer is on it.
const IN_FRONT: Duration = Duration::from_secs(6);
/// A shake: how far it goes to each side, in units, over its time. As a nudge shakes a window.
const SHAKE: [f32; 8] = [0.0, -8.0, 8.0, -6.0, 6.0, -3.0, 3.0, 0.0];
const SHAKE_FOR: Duration = Duration::from_millis(450);
const SHAKE_EVERY_MS: u32 = 15;
/// One notch of the mouse wheel.
const NOTCH: f32 = 120.0;

/// Something happened to the windows, so it may be covered or not any more.
const WINDOWS_CHANGED: u32 = WM_APP;
/// There's something else to show.
const CONTENT_CHANGED: u32 = WM_APP + 1;
const COME_FORWARD: u32 = WM_APP + 2;
const START_SHAKING: u32 = WM_APP + 3;

/// The timers, by what they're for.
const LOOK: usize = 1;
const CHANGE: usize = 2;
const SHAKING: usize = 3;

/// What a panel shows. The app paints it, on the panel's own thread.
pub trait Content: Send + 'static {
    /// What can be pressed on it, such as a button: `()` for a panel that's one big button, or
    /// has nothing to press.
    type Spot: Copy + PartialEq + Send + 'static;

    /// Draws it on the empty card. `pointed` is the spot the pointer is on, if any.
    ///
    /// Called when the content is new, the pointer goes to another spot, the card's size
    /// changes or [`next_change`](Self::next_change) comes, and only while the panel can be
    /// seen.
    fn paint(&mut self, card: &mut Card, pointed: Option<Self::Spot>);

    /// What's at a place on the card, in units from its top left. The pointer is a hand over a
    /// spot, and a press on one is an [`Event::Press`].
    fn spot(&self, _x: f32, _y: f32) -> Option<Self::Spot> {
        None
    }

    /// When it would look different without new content, such as a note that goes away. It's
    /// painted again then, or when it's next seen.
    fn next_change(&self) -> Option<Instant> {
        None
    }
}

/// What someone did with a panel that takes the pointer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event<S> {
    /// The left button went up over a spot, at a place in units from the card's top left.
    Press { spot: S, x: f32, y: f32 },
    /// The wheel turned over it, in notches: more than 0 away from the person. Touchpads send
    /// parts of one.
    Wheel(f32),
    /// It went to another corner, to dock with a panel before it in [`ORDER`].
    Moved(ScreenCorner),
}

/// A key that brings the panel in front of other windows for a moment, and sends it back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// A letter or a digit.
    pub key: char,
}

/// What kind of panel it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    /// Its window's class: the app's in [`ORDER`], which is how other panels find it.
    pub class: &'static str,
    /// Where it goes while no panel before it in [`ORDER`] is there.
    pub corner: ScreenCorner,
    /// In units. Every panel is [`WIDTH`] wide.
    pub height: f32,
    /// Whether it takes the pointer: presses, the wheel and a hand over a spot. Without it,
    /// clicks go through to the desktop.
    pub pointer: bool,
    pub hotkey: Option<Hotkey>,
}

impl Options {
    /// In the bottom right corner, letting clicks through, without a hotkey.
    pub fn new(class: &'static str, height: f32) -> Self {
        Self { class, corner: ScreenCorner::default(), height, pointer: false, hotkey: None }
    }
}

/// Shows a panel until it's dropped.
pub struct Panel<C: Content> {
    next: Arc<Mutex<Option<C>>>,
    thread: Option<JoinHandle<()>>,
    thread_id: u32,
}

impl<C: Content> Panel<C> {
    /// Opens it on a thread of its own. `on_event` is called on that thread.
    pub fn start(
        options: Options,
        content: C,
        on_event: impl Fn(Event<C::Spot>) + Send + 'static,
    ) -> Result<Self> {
        let next = Arc::new(Mutex::new(None));
        let shared = next.clone();
        let (ready, started) = channel();
        let name = options.class.to_string();
        let thread = std::thread::Builder::new().name(name).spawn(move || {
            let view = View::open(options, content, shared, Box::new(on_event));
            // SAFETY: no arguments.
            let thread_id = unsafe { GetCurrentThreadId() };
            // The error stays here, with the view.
            let _ = ready.send(view.as_ref().map(|_| thread_id).map_err(|e| anyhow!("{e:#}")));
            if let Ok(view) = view {
                view.run();
            }
        })?;
        let thread_id = started.recv().context("the panel's thread stopped")??;
        Ok(Self { next, thread: Some(thread), thread_id })
    }

    /// Shows something else. It's drawn now if the panel can be seen, or once it can.
    pub fn show(&self, content: C) {
        *self.next.lock().unwrap_or_else(PoisonError::into_inner) = Some(content);
        self.tell(CONTENT_CHANGED);
    }

    /// In front of other windows for a moment, as with the hotkey.
    pub fn come_forward(&self) {
        self.tell(COME_FORWARD);
    }

    /// Shakes it from side to side for a moment, if it can be seen, unless Windows is set to
    /// show no animations.
    pub fn shake(&self) {
        self.tell(START_SHAKING);
    }

    fn tell(&self, message: u32) {
        // SAFETY: plain values. The thread has a message queue, since it made a window.
        unsafe { PostThreadMessageW(self.thread_id, message, 0, 0) };
    }
}

impl<C: Content> Drop for Panel<C> {
    fn drop(&mut self) {
        self.tell(WM_QUIT);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct View<C: Content> {
    window: HWND,
    hooks: [HWINEVENTHOOK; 2],
    has_hotkey: bool,
    options: Options,
    content: C,
    next: Arc<Mutex<Option<C>>>,
    on_event: Box<dyn Fn(Event<C::Spot>)>,
    card: Option<Card>,
    corner: ScreenCorner,
    /// Where it was drawn last, and whether something has changed since.
    place: RECT,
    stale: bool,
    /// The spot the pointer is on.
    pointed: Option<C::Spot>,
    has_pointer: bool,
    /// Until when it's in front of other windows.
    in_front: Option<Instant>,
    /// When the shake began.
    shaking: Option<Instant>,
}

impl<C: Content> Drop for View<C> {
    fn drop(&mut self) {
        // SAFETY: all were made on this thread, and are freed once.
        unsafe {
            if self.has_hotkey {
                UnregisterHotKey(null_mut(), 1);
            }
            self.hooks.iter().for_each(|&hook| {
                UnhookWinEvent(hook);
            });
            DestroyWindow(self.window);
        }
    }
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if matches!(message, WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE) {
        tell_thread();
    }
    // SAFETY: passes on what Windows gave.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

unsafe extern "system" fn windows_changed(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    tell_thread();
}

/// Both of the above run on the panel's thread, in the middle of getting a message.
fn tell_thread() {
    // SAFETY: plain values.
    unsafe { PostThreadMessageW(GetCurrentThreadId(), WINDOWS_CHANGED, 0, 0) };
}

impl<C: Content> View<C> {
    fn open(
        options: Options,
        content: C,
        next: Arc<Mutex<Option<C>>>,
        on_event: Box<dyn Fn(Event<C::Spot>)>,
    ) -> Result<Self> {
        let class: Vec<u16> = options.class.encode_utf16().chain([0]).collect();
        // SAFETY: valid pointers to texts that end with a 0. The class may exist already from an
        // earlier panel, and then it's the same.
        let window = unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let app = GetModuleHandleW(null());
            let about = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: app,
                lpszClassName: class.as_ptr(),
                ..Default::default()
            };
            RegisterClassW(&about);
            // Not in the taskbar, and never active, so a click doesn't take the keyboard away
            // from another window. Without the pointer, clicks go through it.
            let through = if options.pointer { 0 } else { WS_EX_TRANSPARENT };
            let style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | through;
            let (none, menu, class) = (null_mut(), null_mut(), class.as_ptr());
            CreateWindowExW(style, class, class, WS_POPUP, 0, 0, 1, 1, none, menu, app, null())
        };
        if window.is_null() {
            bail!("creating the panel failed: {}", std::io::Error::last_os_error());
        }
        let has_hotkey = options.hotkey.is_some_and(register);
        let hook = |from, to| {
            // SAFETY: the function has the right signature and lives as long as the program.
            unsafe {
                SetWinEventHook(
                    from,
                    to,
                    null_mut(),
                    Some(windows_changed),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT,
                )
            }
        };
        let hooks = [
            hook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            hook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
        ];
        Ok(Self {
            window,
            hooks,
            has_hotkey,
            options,
            content,
            next,
            on_event,
            card: None,
            corner: options.corner,
            place: RECT::default(),
            stale: true,
            pointed: None,
            has_pointer: false,
            in_front: None,
            shaking: None,
        })
    }

    fn run(mut self) {
        self.look();
        // SAFETY: an open window.
        unsafe { ShowWindow(self.window, SW_SHOWNOACTIVATE) };
        self.look();
        let mut message = MSG::default();
        // SAFETY: a valid out-pointer.
        while unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } > 0 {
            match (message.message, message.wParam) {
                (WM_TIMER, SHAKING) => self.shake_on(),
                (WM_TIMER, CHANGE) => {
                    self.stop(CHANGE);
                    self.stale = true;
                    self.draw_if_seen();
                }
                (WM_TIMER, _) | (WINDOWS_CHANGED, _) => self.look(),
                (CONTENT_CHANGED, _) => {
                    let next = self.next.lock().unwrap_or_else(PoisonError::into_inner).take();
                    if let Some(content) = next {
                        self.content = content;
                        self.stale = true;
                        self.draw_if_seen();
                    }
                }
                (WM_HOTKEY, _) if self.in_front.is_some() => self.go_back(),
                (WM_HOTKEY | COME_FORWARD, _) => self.come_forward(),
                (START_SHAKING, _) => self.start_shaking(),
                (WM_MOUSEMOVE, _) => self.point(position(message.lParam)),
                (WM_MOUSELEAVE, _) => self.leave(),
                (WM_LBUTTONUP, _) => self.press(position(message.lParam)),
                (WM_MOUSEWHEEL, wheel) => {
                    (self.on_event)(Event::Wheel(f32::from((wheel >> 16) as i16) / NOTCH));
                }
                // SAFETY: a message from GetMessageW.
                _ => {
                    unsafe { DispatchMessageW(&message) };
                }
            }
        }
    }

    /// Makes sure it's where it should be, and draws it if something has changed.
    fn look(&mut self) {
        self.after(LOOK, LOOK_EVERY_MS);
        let before = before(self.options.class);
        if self.in_front.is_some_and(|until| !self.has_pointer && Instant::now() >= until) {
            self.go_back();
        } else if self.in_front.is_none() {
            stay_on_desktop(self.window, &before);
        }
        let docked: Vec<Rect> = before.iter().filter_map(|&window| shown_at(window)).collect();
        let (place, corner) = self.where_to(&docked);
        if corner != self.corner {
            self.corner = corner;
            (self.on_event)(Event::Moved(corner));
        }
        if !is_same(place, self.place) {
            self.place = place;
            // Even if it's covered there, or it would stay where it was.
            self.draw();
        }
        self.draw_if_seen();
    }

    /// How many pixels one unit is.
    fn scale(&self) -> f32 {
        // SAFETY: an open window.
        unsafe { GetDpiForWindow(self.window) }.max(96) as f32 / 96.0
    }

    fn where_to(&self, docked: &[Rect]) -> (RECT, ScreenCorner) {
        let mut area = RECT::default();
        // The main screen, without the taskbar.
        // SAFETY: a valid pointer.
        unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut area).cast(), 0) };
        let scale = self.scale();
        let px = |units: f32| (units * scale).round() as i32;
        let size = (px(WIDTH), px(self.options.height));
        let (place, corner) = dock::place(from(area), self.corner, size, scale, docked);
        (
            RECT { left: place.left, top: place.top, right: place.right, bottom: place.bottom },
            corner,
        )
    }

    fn draw_if_seen(&mut self) {
        if self.stale && self.can_be_seen() {
            self.draw();
        }
    }

    fn draw(&mut self) {
        self.stale = false;
        let (height, scale) = (self.options.height, self.scale());
        if !self.card.as_ref().is_some_and(|card| card.fits(height, scale)) {
            self.card = Card::new(height, scale);
        }
        let Some(card) = &mut self.card else { return };
        card.clear();
        self.content.paint(card, self.pointed);
        let (width, height) = card.size();
        let (at, size) =
            (POINT { x: self.place.left, y: self.place.top }, SIZE { cx: width, cy: height });
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let (from, screen) = (POINT::default(), null_mut());
        // SAFETY: an open window, and valid pointers.
        unsafe {
            UpdateLayeredWindow(
                self.window,
                screen,
                &at,
                &size,
                card.dc(),
                &from,
                0,
                &blend,
                ULW_ALPHA,
            )
        };
        match self.content.next_change() {
            Some(at) => {
                let wait = at.saturating_duration_since(Instant::now()).as_millis();
                self.after(CHANGE, wait.clamp(1, u128::from(u32::MAX)) as u32);
            }
            None => self.stop(CHANGE),
        }
    }

    /// Whether any part of it isn't covered. Looks at what's on top in a few places.
    fn can_be_seen(&self) -> bool {
        let r = self.place;
        let inside = (r.right - r.left) / 10;
        let (left, right) = (r.left + inside, r.right - inside);
        let (top, bottom) = (r.top + inside, r.bottom - inside);
        let middle = ((left + right) / 2, (top + bottom) / 2);
        let places = [(left, top), (right, top), (left, bottom), (right, bottom), middle];
        places.into_iter().any(|(x, y)| {
            // SAFETY: plain values. A window can close at any time, and then this finds none.
            let top = unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) };
            top == self.window || is_desktop(top)
        })
    }

    fn after(&self, timer: usize, ms: u32) {
        // SAFETY: an open window. The same number replaces the timer that's there.
        unsafe { SetTimer(self.window, timer, ms, None) };
    }

    fn stop(&self, timer: usize) {
        // SAFETY: an open window. A timer that isn't there is fine.
        unsafe { KillTimer(self.window, timer) };
    }

    fn come_forward(&mut self) {
        self.in_front = Some(Instant::now() + IN_FRONT);
        self.set_level(HWND_TOPMOST);
        self.draw();
    }

    fn go_back(&mut self) {
        self.in_front = None;
        self.set_level(HWND_NOTOPMOST);
        stay_on_desktop(self.window, &before(self.options.class));
    }

    fn set_level(&self, level: HWND) {
        let how = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        // SAFETY: an open window.
        unsafe { SetWindowPos(self.window, level, 0, 0, 0, 0, how) };
    }

    fn start_shaking(&mut self) {
        let mut animations = 1;
        // SAFETY: a valid pointer to a BOOL, as the setting is.
        unsafe {
            SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut animations).cast(), 0)
        };
        if animations != 0 && self.shaking.is_none() && self.can_be_seen() {
            self.shaking = Some(Instant::now());
            self.after(SHAKING, SHAKE_EVERY_MS);
        }
    }

    fn shake_on(&mut self) {
        let Some(began) = self.shaking else { return self.stop(SHAKING) };
        let along = began.elapsed().as_secs_f32() / SHAKE_FOR.as_secs_f32();
        let offset = if along >= 1.0 {
            self.shaking = None;
            self.stop(SHAKING);
            0.0
        } else {
            // Between two of the steps.
            let at = along * (SHAKE.len() - 1) as f32;
            let (step, part) = (at as usize, at.fract());
            SHAKE[step] + (SHAKE[step + 1] - SHAKE[step]) * part
        };
        let x = self.place.left + (offset * self.scale()).round() as i32;
        let how = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        // SAFETY: an open window.
        unsafe { SetWindowPos(self.window, null_mut(), x, self.place.top, 0, 0, how) };
    }

    /// What's at a place in the window, in pixels, and where that is in units.
    fn spot(&self, (x, y): (i32, i32)) -> (Option<C::Spot>, f32, f32) {
        let scale = self.scale();
        let (x, y) = (x as f32 / scale, y as f32 / scale);
        (self.content.spot(x, y), x, y)
    }

    fn point(&mut self, at: (i32, i32)) {
        if !self.has_pointer {
            self.has_pointer = true;
            let mut event = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: self.window,
                dwHoverTime: 0,
            };
            // SAFETY: a valid pointer.
            unsafe { TrackMouseEvent(&mut event) };
        }
        let (spot, ..) = self.spot(at);
        let cursor = if spot.is_some() { IDC_HAND } else { IDC_ARROW };
        // SAFETY: cursors that Windows brings along.
        unsafe { SetCursor(LoadCursorW(null_mut(), cursor)) };
        if spot != self.pointed {
            self.pointed = spot;
            self.stale = true;
            self.draw_if_seen();
        }
    }

    fn leave(&mut self) {
        self.has_pointer = false;
        if self.in_front.is_some() {
            self.in_front = Some(Instant::now() + IN_FRONT);
        }
        if self.pointed.take().is_some() {
            self.stale = true;
            self.draw_if_seen();
        }
    }

    fn press(&mut self, at: (i32, i32)) {
        if let (Some(spot), x, y) = self.spot(at) {
            (self.on_event)(Event::Press { spot, x, y });
        }
    }
}

/// Whether Windows took it. Another program may have it already, and then the panel works
/// without.
fn register(hotkey: Hotkey) -> bool {
    let flag = |on: bool, flag: HOT_KEY_MODIFIERS| if on { flag } else { 0 };
    let keys = flag(hotkey.ctrl, MOD_CONTROL)
        | flag(hotkey.alt, MOD_ALT)
        | flag(hotkey.shift, MOD_SHIFT)
        | MOD_NOREPEAT;
    // Letters and digits are their own key codes, in capitals.
    let key = u32::from(hotkey.key.to_ascii_uppercase());
    // SAFETY: plain values. The key goes to this thread's queue.
    let taken = unsafe { RegisterHotKey(null_mut(), 1, keys, key) } != 0;
    if !taken {
        eprintln!("the panel's hotkey is in use by another program");
    }
    taken
}

/// The windows of the panels before this one in [`ORDER`], that are there, nearest the corner
/// first.
fn before(class: &str) -> Vec<HWND> {
    let mine = ORDER.iter().position(|&other| other == class).unwrap_or(ORDER.len());
    ORDER[..mine]
        .iter()
        .filter_map(|class| {
            let class: Vec<u16> = class.encode_utf16().chain([0]).collect();
            // SAFETY: the name ends with a 0. Finds nothing if there's no such window.
            let window = unsafe { FindWindowW(class.as_ptr(), null()) };
            (!window.is_null()).then_some(window)
        })
        .collect()
}

/// Where a window is, if it's shown.
fn shown_at(window: HWND) -> Option<Rect> {
    let mut place = RECT::default();
    // SAFETY: a valid pointer. The window can close at any time, and then these fail.
    let is_there =
        unsafe { IsWindowVisible(window) != 0 && GetWindowRect(window, &mut place) != 0 };
    is_there.then(|| from(place))
}

fn from(r: RECT) -> Rect {
    Rect { left: r.left, top: r.top, right: r.right, bottom: r.bottom }
}

/// In the window. Can be negative.
fn position(lparam: LPARAM) -> (i32, i32) {
    (i32::from(lparam as i16), i32::from((lparam >> 16) as i16))
}

fn is_same(a: RECT, b: RECT) -> bool {
    (a.left, a.top, a.right, a.bottom) == (b.left, b.top, b.right, b.bottom)
}

fn is_desktop(window: HWND) -> bool {
    let mut class = [0u16; 16];
    // SAFETY: `class` is writable for its length. Finds nothing if the window is gone.
    let len = unsafe { GetClassNameW(window, class.as_mut_ptr(), class.len() as i32) };
    let class = String::from_utf16_lossy(&class[..len.max(0) as usize]);
    matches!(class.as_str(), "Progman" | "WorkerW")
}

/// The window with the desktop's icons.
fn desktop() -> Option<HWND> {
    let icons = windows_sys::w!("SHELLDLL_DefView");
    // SAFETY: the names end with a 0. A window can close at any time, and then these return
    // null.
    unsafe {
        let main = FindWindowExW(null_mut(), null_mut(), windows_sys::w!("Progman"), null());
        if !main.is_null() && !FindWindowExW(main, null_mut(), icons, null()).is_null() {
            return Some(main);
        }
        // Some wallpaper changes move the icons into one of these.
        let mut worker = null_mut();
        loop {
            worker = FindWindowExW(null_mut(), worker, windows_sys::w!("WorkerW"), null());
            if worker.is_null() {
                return (!main.is_null()).then_some(main);
            }
            if !FindWindowExW(worker, null_mut(), icons, null()).is_null() {
                return Some(worker);
            }
        }
    }
}

/// Puts it right above the desktop and the panels before it. "Show desktop" raises the desktop
/// above all windows rather than hiding them, so just staying at the back isn't enough.
///
/// Each panel does the same, and skips only those before it, so none of them trade places.
/// ROCI's released overlay goes right above the desktop, and Tycho's right above that.
fn stay_on_desktop(window: HWND, before: &[HWND]) {
    let Some(desktop) = desktop() else { return };
    // SAFETY: open windows, or errors if one just closed.
    unsafe {
        let mut above = GetWindow(desktop, GW_HWNDPREV);
        while before.contains(&above) {
            above = GetWindow(above, GW_HWNDPREV);
        }
        if above != window {
            // Null means at the top.
            SetWindowPos(window, above, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_can_be_negative() {
        assert_eq!(position(0x0005_0003), (3, 5));
        assert_eq!(position(0xFFFE_FFFF_u32 as LPARAM), (-1, -2));
    }

    #[test]
    fn nothing_comes_before_the_first() {
        assert!(before(ORDER[0]).is_empty());
    }
}
