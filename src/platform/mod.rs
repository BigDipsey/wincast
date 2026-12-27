mod app_switcher;
mod apps;
mod autostart;
#[cfg(windows)]
mod brightness;
mod clipboard;
mod cloud_files;
#[cfg(windows)]
mod command;
mod device;
mod folders;
mod hotkeys;
mod icon_files;
#[cfg(windows)]
mod keyboard;
mod level;
#[cfg(not(windows))]
mod linux;
mod memory;
#[cfg(any(windows, test))]
mod night_light;
mod notification;
mod ports;
mod previous_window;
mod process;
mod processes;
#[cfg(windows)]
mod screens;
mod script;
mod sound;
mod system_control;
mod system_settings;
mod terminal;
#[cfg(any(windows, test))]
mod terminal_start;
mod text;
mod thumbnail;
mod update;
mod variables;
#[cfg(windows)]
mod volume;
mod walk;
mod win_key;
mod window;
mod window_control;
mod window_layout;
mod window_spot;

pub use app_switcher::{AppSwitcher, app_switcher};
pub use apps::{find_program, installed_apps, start_app, start_as_admin};
pub use autostart::set_autostart;
pub use clipboard::clipboard_version;
pub use cloud_files::is_online_only;
pub use device::{DeviceReader, DeviceUsage};
pub use folders::{config_folder, home_folder, user_folder};
pub use hotkeys::{Hotkeys, LAUNCHER, pretty_keys, send_hotkeys};
pub use icon_files::{IconFile, load_icons};
pub use level::Level;
pub use memory::{free_memory_when_unused, keep_memory};
pub use notification::{announce, notify};
pub use ports::{Port, open_ports};
pub use previous_window::{paste, remember_window};
pub use process::{Signal, claim_instance, show_error, wait_for_desktop};
pub use processes::{Process, ProcessId, ProcessReader, end_processes};
pub use script::{SCRIPT_ENDINGS, ScriptNews, start_script, stop_script};
pub use sound::{SOUND_ENDINGS, play_sound, stop_sound};
pub use system_control::{SystemAction, SystemControl, system_control};
pub use system_settings::{SystemSettings, system_settings};
pub use terminal::{Shell, installed_shells, open_terminal};
pub use thumbnail::{Thumbnail, load_thumbnail};
pub use update::{installer, update_folder};
pub use variables::user_variable;
pub use walk::visit_files;
pub use win_key::{set_win_key, win_key_help};
pub use window::{application, hide_window, is_focused, prepare_window, show_window, window_decorations, window_kind};
pub use window_control::{WindowAction, WindowControl, window_control};
pub use window_layout::Placement;
pub use window_spot::Spot;
