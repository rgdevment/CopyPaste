#![cfg(target_os = "windows")]

pub mod capture;
pub mod content;
pub mod drop;
pub mod formats;
pub mod paste;
pub mod private;
pub mod restore;
pub mod stuck;
pub mod transfer;
pub mod virtual_files;
pub mod watch;
pub mod watching;

pub const REQUIRES_FOREGROUND_TARGET: bool = true;
