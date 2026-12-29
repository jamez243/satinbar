//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod agents;
pub mod applist;
pub mod banner;
pub mod blink;
pub mod bluetooth;
pub mod boxes;
pub mod bubble;
pub mod calc;
pub mod calendars;
pub mod chats;
pub mod codes;
pub mod commands;
pub mod config;
pub mod copilot;
pub mod counters;
pub mod date;
pub mod downloads;
pub mod edit;
pub mod feeds;
pub mod finger;
pub mod flow;
pub mod glyphs;
pub mod gpu;
pub mod habits;
pub mod hush;
pub mod i18n;
pub mod ics;
pub mod jumps;
pub mod keyboard;
pub mod kinds;
pub mod layout;
pub mod light;
pub mod llm;
pub mod local;
pub mod looks;
pub mod lyrics;
pub mod night;
pub mod own;
pub mod qr;
pub mod quickadd;
pub mod release;
pub mod removal;
pub mod search;
pub mod secrets;
pub mod start;
pub mod stash;
pub mod stats;
pub mod status;
pub mod store;
pub mod tasks;
pub mod theme;
pub mod toast;
pub mod tray_menu;
pub mod usage;
pub mod wheel;

pub use smooth_shapes::{color, geom, rect, Rect};

/// The one place the product name lives.
pub const APP: &str = "Smooth";
/// What people see. `APP` stays the name of the folder with the settings, of the entries in the registry and of the answer
/// to `--version`, which copies from before the new name check before they update.
pub const NAME: &str = "Satinbar";
