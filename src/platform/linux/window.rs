use std::time::{Duration, Instant};

use gpui_kit::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::errors::ReplyError;
use x11rb::properties::{WmSizeHints, WmSizeHintsSpecification};
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

use super::screens::screen_with_pointer;
use super::x11::{Desktop, desktop};
use crate::platform::Spot;

const WITHDRAWN: u32 = 0;
const PAUSE: Duration = Duration::from_millis(2);
const LONGEST_WAIT: Duration = Duration::from_millis(500);
const NO_DECORATIONS: [u32; 5] = [0b10, 0, 0, 0, 0];
const STATES: [&str; 3] = ["_NET_WM_STATE_ABOVE", "_NET_WM_STATE_SKIP_TASKBAR", "_NET_WM_STATE_SKIP_PAGER"];

pub fn application() -> Application {
    let environment = GraphicalEnvironment::detect();
    let has_x11 = environment.x11_display.as_ref().is_some_and(|display| !display.is_empty());
    let wayland_display = environment.wayland_display.clone().filter(|_| !has_x11);
    let request = WindowingRequest::Windowed(GraphicalEnvironment { wayland_display, ..environment });
    gpui_kit::application().with_windowing(request)
}

pub fn window_kind() -> WindowKind {
    WindowKind::Normal
}

pub fn window_decorations() -> WindowDecorations {
    if desktop().is_some() { WindowDecorations::Server } else { WindowDecorations::Client }
}

pub fn prepare_window(window: &mut gpui_kit::Window, is_hidden: bool, size: Size<Pixels>, spot: Spot) {
    if let Some((desktop, id)) = desktop().zip(window_id(window)) {
        wait_until_managed(desktop, id, true);
        let result = hide(desktop, id).and_then(|()| describe(desktop, id));
        wait_until_managed(desktop, id, false);
        report(if is_hidden { result } else { result.and_then(|()| show(desktop, id, scaled(window, size), spot)) });
    }
}

pub fn is_focused(window: &gpui_kit::Window) -> bool {
    let Some((desktop, id)) = desktop().zip(window_id(window)) else { return window.is_window_active() };
    let focus = desktop.server.get_input_focus().ok().and_then(|focus| focus.reply().ok());
    focus.is_some_and(|focus| focus.focus == id)
}

pub fn show_window(window: &mut gpui_kit::Window, size: Size<Pixels>, spot: Spot) {
    if window.viewport_size() != size {
        window.resize(size);
    }
    let Some((desktop, id)) = desktop().zip(window_id(window)) else { return window.activate_window() };
    report(show(desktop, id, scaled(window, size), spot));
}

pub fn hide_window(window: &mut gpui_kit::Window) {
    let Some((desktop, id)) = desktop().zip(window_id(window)) else { return window.minimize_window() };
    report(hide(desktop, id));
}

fn scaled(window: &gpui_kit::Window, size: Size<Pixels>) -> (i32, i32) {
    let scale = window.scale_factor();
    ((f32::from(size.width) * scale) as i32, (f32::from(size.height) * scale) as i32)
}

fn report(result: Result<(), ReplyError>) {
    if let Err(error) = result {
        eprintln!("could not show or hide the window: {error}");
    }
}

fn window_id(window: &gpui_kit::Window) -> Option<u32> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Xcb(handle) => Some(handle.window.get()),
        RawWindowHandle::Xlib(handle) => u32::try_from(handle.window).ok(),
        _ => None,
    }
}

fn show(desktop: &Desktop, window: u32, size: (i32, i32), spot: Spot) -> Result<(), ReplyError> {
    move_to(desktop, window, size, spot)?;
    desktop.set_atoms(window, "_NET_WM_STATE", &STATES)?;
    desktop.server.map_window(window)?.check()?;
    desktop.activate(window)
}

fn hide(desktop: &Desktop, window: u32) -> Result<(), ReplyError> {
    desktop.server.unmap_window(window)?.check()?;
    let event = UnmapNotifyEvent {
        response_type: UNMAP_NOTIFY_EVENT,
        sequence: 0,
        event: desktop.root,
        window,
        from_configure: false,
    };
    let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
    desktop.server.send_event(false, desktop.root, mask, event)?.check()
}

fn wait_until_managed(desktop: &Desktop, window: u32, is_managed: bool) {
    let start = Instant::now();
    while desktop.has_window_manager() && start.elapsed() < LONGEST_WAIT {
        let state = desktop.numbers(window, "WM_STATE").first().copied().unwrap_or(WITHDRAWN);
        if (state != WITHDRAWN) == is_managed {
            return;
        }
        std::thread::sleep(PAUSE);
    }
}

fn describe(desktop: &Desktop, window: u32) -> Result<(), ReplyError> {
    desktop.set_atoms(window, "_NET_WM_WINDOW_TYPE", &["_NET_WM_WINDOW_TYPE_DIALOG"])?;
    let name = desktop.atom("_MOTIF_WM_HINTS")?;
    desktop.server.change_property32(PropMode::REPLACE, window, name, name, &NO_DECORATIONS)?.check()
}

fn move_to(desktop: &Desktop, window: u32, (w, h): (i32, i32), spot: Spot) -> Result<(), ReplyError> {
    let Some(screen) = screen_with_pointer(desktop) else { return Ok(()) };
    let (x, y) = spot.place(screen, w, h);
    desktop.server.configure_window(window, &ConfigureWindowAux::new().x(x).y(y))?.check()?;
    let mut hints = WmSizeHints::get_normal_hints(&desktop.server, window)?.reply()?.unwrap_or_default();
    hints.position = Some((WmSizeHintsSpecification::UserSpecified, x, y));
    hints.set_normal_hints(&desktop.server, window)?.check()
}
