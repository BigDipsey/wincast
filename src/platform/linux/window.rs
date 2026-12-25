use std::time::{Duration, Instant};

use gpui_kit::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::errors::ReplyError;
use x11rb::properties::{WmSizeHints, WmSizeHintsSpecification};
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

use super::screens::screen_with_pointer;
use super::x11::{Desktop, desktop};
use crate::platform::window_layout::{Placement, Rect, place};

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

pub fn prepare_window(window: &mut gpui_kit::Window, is_hidden: bool) {
    if let Some((desktop, id)) = desktop().zip(window_id(window)) {
        wait_until_managed(desktop, id, true);
        let result = hide(desktop, id).and_then(|()| describe(desktop, id));
        wait_until_managed(desktop, id, false);
        report(if is_hidden { result } else { result.and_then(|()| show(desktop, id)) });
    }
}

pub fn is_focused(window: &gpui_kit::Window) -> bool {
    let Some((desktop, id)) = desktop().zip(window_id(window)) else { return window.is_window_active() };
    let focus = desktop.server.get_input_focus().ok().and_then(|focus| focus.reply().ok());
    focus.is_some_and(|focus| focus.focus == id)
}

pub fn set_visible(window: &mut gpui_kit::Window, visible: bool) {
    let Some((desktop, id)) = desktop().zip(window_id(window)) else {
        return if visible { window.activate_window() } else { window.minimize_window() };
    };
    report(if visible { show(desktop, id) } else { hide(desktop, id) });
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

fn show(desktop: &Desktop, window: u32) -> Result<(), ReplyError> {
    center(desktop, window)?;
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

fn center(desktop: &Desktop, window: u32) -> Result<(), ReplyError> {
    let size = desktop.server.get_geometry(window)?.reply()?;
    let Some(screen) = screen_with_pointer(desktop) else { return Ok(()) };
    let place = place(Placement::Center, screen, Rect { x: 0, y: 0, w: size.width.into(), h: size.height.into() });
    desktop.server.configure_window(window, &ConfigureWindowAux::new().x(place.x).y(place.y))?.check()?;
    let mut hints = WmSizeHints::get_normal_hints(&desktop.server, window)?.reply()?.unwrap_or_default();
    hints.position = Some((WmSizeHintsSpecification::UserSpecified, place.x, place.y));
    hints.set_normal_hints(&desktop.server, window)?.check()
}
