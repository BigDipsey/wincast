#[cfg(not(windows))]
mod desktop_key;
mod entries;
mod files;
mod hotkeys;
mod look;
mod settings;
mod terminal;
mod timers;
mod usage;
mod version;

#[cfg(not(windows))]
pub use desktop_key::{forget_desktop_key, load_desktop_key, save_desktop_key};
pub use entries::{Entry, EntryList};
pub use files::folder;
pub use hotkeys::{load_hotkeys, save_hotkeys};
pub use look::{Look, load_look, look_changed, look_file, save_look};
pub use settings::Settings;
pub use terminal::{
    Completions, ShellCommand, TerminalState, completions_file, load_completions, load_terminal, save_terminal,
};
pub use timers::{Timer, load_timers, save_timers};
pub use usage::Usage;
pub use version::{load_version, save_version};
