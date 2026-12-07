//! The core that nerdstep's desktop apps share.
//!
//! `store` is always there. `desktop`, `login` and `updates` need Tauri, so each is behind a
//! feature of the same name, and an app turns on the ones it uses.

#[cfg(feature = "desktop")]
pub mod desktop;
#[cfg(feature = "login")]
pub mod login;
pub mod store;
#[cfg(feature = "updates")]
pub mod updates;
