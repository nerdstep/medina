//! A panel on the desktop: a small card behind all windows that shows an app at a glance.
//!
//! It's always there, so it has to cost next to nothing. Windows draws it directly instead of a
//! web page, and while something covers it, nothing is drawn. The window, its place, the card
//! and what it reacts to are here. What it shows, what can be pressed on it and what a press does
//! are the app's: it gives the panel a [`Content`], and hears [`Event`]s back.
//!
//! Panels dock. In a corner, ROCI's is nearest the edge of the screen, then Tycho's, then
//! Tightbeam's, and none covers another: see [`ORDER`].
//!
//! Only Windows has it so far. [`ScreenCorner`] is there on every system, as apps save it with
//! their settings. The crate shares functions, not commands: turning a panel on is the app's.
//!
//! ```ignore
//! struct Hello;
//!
//! impl Content for Hello {
//!     type Spot = ();
//!     fn paint(&mut self, card: &mut Card, _: Option<()>) {
//!         card.text("Hello", [PADDING, PADDING, card.width() - PADDING, 32.0], Text::default());
//!     }
//!     // All of it can be pressed.
//!     fn spot(&self, _: f32, _: f32) -> Option<()> {
//!         Some(())
//!     }
//! }
//!
//! let options = Options::new("Tightbeam panel", 46.0);
//! let panel = Panel::start(options, Hello, |event| println!("{event:?}"))?;
//! ```

#[cfg(windows)]
mod card;
// The placement is plain arithmetic, so its tests run everywhere.
#[cfg(any(windows, test))]
mod dock;
#[cfg(windows)]
mod png;
#[cfg(windows)]
mod window;

use serde::{Deserialize, Serialize};

#[cfg(windows)]
pub use card::{
    CARD, CARD_ALPHA, CORNER, Card, Color, DATA, DESTRUCTIVE, LABEL, MUTED, PADDING, SUCCESS, Text,
    VALUE, WARNING, WIDTH, render,
};
#[cfg(windows)]
pub use window::{Content, Event, Hotkey, Options, Panel};

/// A corner of the screen, for a panel. Not `desktop::Corner`, the corner of the tray icon that a
/// dot goes in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreenCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

/// The panels that dock together, by the class of their window, nearest the corner first.
///
/// These are the classes the apps' released copies use, so a copy from before this module still
/// finds its neighbours, and they find it. Each panel sits beyond the ones before it here, in the
/// corner of the first one that's there, and looks at none after it. A new app's panel goes at
/// the end. A panel whose class isn't here goes after all of them.
pub const ORDER: [&str; 3] = ["ROCI overlay", "Tycho panel", "Tightbeam panel"];
