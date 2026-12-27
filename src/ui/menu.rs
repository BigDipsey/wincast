use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Action, Launcher, Menu};
use crate::ui::parts::*;
use crate::ui::theme::*;

pub fn menu(launcher: &Launcher, highlighted: usize, cx: &mut Context<Launcher>) -> Div {
    let actions = launcher.actions().into_iter().enumerate();
    let rows: Vec<_> = actions.map(|(at, action)| row(at, action, at == highlighted, cx)).collect();
    let menu = at_bar(popup().absolute(), 52.);
    let menu = if launcher.menu_kind == Menu::App { menu.left(px(8.)) } else { menu.right(px(8.)) };
    menu.w(px(280.)).children(rows)
}

fn row(at: usize, action: Action, is_highlighted: bool, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let theme = theme().on_menu(is_highlighted);
    let red = theme.readable(RED);
    let (text, icon) = if action.is_destructive { (red, red) } else { (theme.text, theme.soft) };
    popup_line(is_highlighted)
        .id(("action", at))
        .text_color(rgba(text))
        .child(symbol(action.icon).size(px(15.)).text_color(rgba(icon)))
        .child(div().flex_1().child(action.name.clone()))
        .child(div().flex().gap_1().children(action.shortcut.iter().map(|name| key(*name, theme))))
        .when(at == 0, |row| row.child(key_icon("corner-down-left", theme)))
        .on_click(cx.listener(move |launcher, _, window, cx| launcher.run_action(at, window, cx)))
}
