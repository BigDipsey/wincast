use std::cell::RefCell;
use std::collections::HashMap;

use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::ConnectionExt as _;

use super::paste::previous_window;
use super::screens::screens;
use super::x11::{Desktop, desktop};
use crate::platform::window_layout::{Rect, place, place_on_other_screen};
use crate::platform::{WindowAction, WindowControl};

const REMOVE: u32 = 0;
const ADD: u32 = 1;
const ICONIC: u32 = 3;
const FROM_A_PAGER: u32 = 2;
const MOVE_AND_RESIZE: u32 = 1 | 0b1111 << 8 | FROM_A_PAGER << 12;

#[derive(Default)]
pub struct X11WindowControl {
    old_places: RefCell<HashMap<u32, Rect>>,
}

impl WindowControl for X11WindowControl {
    fn run(&self, action: WindowAction) -> Result<(), String> {
        let desktop = desktop().ok_or("This needs X11")?;
        let window = previous_window().ok_or("No window to move")?;
        let result = match action {
            WindowAction::Maximize => set_maximized(desktop, window, ADD),
            WindowAction::Minimize => desktop.send(window, "WM_CHANGE_STATE", [ICONIC, 0, 0, 0, 0]),
            _ => return self.move_window(desktop, window, action),
        };
        result.map_err(|error| error.to_string())
    }
}

impl X11WindowControl {
    fn move_window(&self, desktop: &Desktop, window: u32, action: WindowAction) -> Result<(), String> {
        let frame = Frame::of(desktop, window).ok_or("This window can't be moved")?;
        let screens = screens(desktop);
        let now = frame.visible;
        let at = screens.iter().position(|screen| contains_middle(screen, &now)).unwrap_or(0);
        let screen = *screens.get(at).ok_or("No display found")?;
        let other = |step: usize| match screens.len() {
            0 | 1 => Err("There is only one display"),
            count => Ok(screens[(at + step) % count]),
        };
        let mut old_places = self.old_places.borrow_mut();
        let new = match action {
            WindowAction::Restore => old_places.remove(&window).ok_or("This window was not moved yet")?,
            WindowAction::NextDisplay => place_on_other_screen(now, screen, other(1)?),
            WindowAction::PreviousDisplay => place_on_other_screen(now, screen, other(screens.len() - 1)?),
            WindowAction::Place(placement) => place(placement, screen, now),
            WindowAction::Maximize | WindowAction::Minimize => return Ok(()),
        };
        if action != WindowAction::Restore {
            old_places.entry(window).or_insert(now);
        }
        let result = set_maximized(desktop, window, REMOVE).and_then(|()| frame.move_to(desktop, window, new));
        result.map_err(|error| error.to_string())
    }
}

struct Frame {
    visible: Rect,
    border: [i32; 4],
    shadow: [i32; 4],
}

impl Frame {
    fn of(desktop: &Desktop, window: u32) -> Option<Self> {
        let size = desktop.server.get_geometry(window).ok()?.reply().ok()?;
        let corner = desktop.server.translate_coordinates(window, desktop.root, 0, 0).ok()?.reply().ok()?;
        let border = edges(desktop, window, "_NET_FRAME_EXTENTS");
        let shadow = edges(desktop, window, "_GTK_FRAME_EXTENTS");
        let [left, right, top, bottom] = std::array::from_fn(|side| border[side] - shadow[side]);
        let visible = Rect {
            x: i32::from(corner.dst_x) - left,
            y: i32::from(corner.dst_y) - top,
            w: i32::from(size.width) + left + right,
            h: i32::from(size.height) + top + bottom,
        };
        Some(Frame { visible, border, shadow })
    }

    fn move_to(&self, desktop: &Desktop, window: u32, new: Rect) -> Result<(), ReplyError> {
        let [left, right, top, bottom]: [i32; 4] = std::array::from_fn(|side| self.border[side] - self.shadow[side]);
        let (x, y) = (new.x - self.shadow[0], new.y - self.shadow[2]);
        let (w, h) = ((new.w - left - right).max(1), (new.h - top - bottom).max(1));
        desktop.send(window, "_NET_MOVERESIZE_WINDOW", [MOVE_AND_RESIZE, x as u32, y as u32, w as u32, h as u32])
    }
}

fn edges(desktop: &Desktop, window: u32, name: &'static str) -> [i32; 4] {
    let numbers = desktop.numbers(window, name);
    std::array::from_fn(|side| numbers.get(side).map_or(0, |edge| *edge as i32))
}

fn set_maximized(desktop: &Desktop, window: u32, action: u32) -> Result<(), ReplyError> {
    let vertical = desktop.atom("_NET_WM_STATE_MAXIMIZED_VERT")?;
    let horizontal = desktop.atom("_NET_WM_STATE_MAXIMIZED_HORZ")?;
    desktop.send(window, "_NET_WM_STATE", [action, vertical, horizontal, FROM_A_PAGER, 0])
}

fn contains_middle(screen: &Rect, window: &Rect) -> bool {
    let (x, y) = (window.x + window.w / 2, window.y + window.h / 2);
    (screen.x..screen.x + screen.w).contains(&x) && (screen.y..screen.y + screen.h).contains(&y)
}

#[cfg(test)]
mod tests {
    use super::contains_middle;
    use crate::platform::window_layout::Rect;

    #[test]
    fn finds_the_screen_of_a_window() {
        let screen = |x| Rect { x, y: 0, w: 1920, h: 1080 };
        let window = Rect { x: 1800, y: 100, w: 400, h: 300 };
        assert!(!contains_middle(&screen(0), &window));
        assert!(contains_middle(&screen(1920), &window));
    }
}
