//! Everything that differs between operating systems: finding browsers,
//! starting them, their icons, and becoming the default browser. Each module
//! offers the same functions, and only the one for this system is built.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(mobile)]
mod mobile;
#[cfg(mobile)]
pub use mobile::*;

// Desktop entries are only read on Linux, but the parser is tested everywhere.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub mod desktop_entry;
