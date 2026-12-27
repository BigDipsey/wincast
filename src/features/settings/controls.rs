use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::ui::parts::{explained, key, line, popup_line, swatch, symbol};
use crate::ui::theme::{Theme, theme};

pub fn row(
    at: usize,
    is_selected: bool,
    icon: Div,
    name: impl Into<SharedString>,
    details: &'static str,
) -> Stateful<Div> {
    let theme = theme_of(is_selected);
    let name = div().flex_1().min_w_0().truncate().child(name.into());
    let row = line(is_selected, !details.is_empty()).id(("row", at)).child(icon);
    if details.is_empty() { row.child(name) } else { row.child(explained(name, details, theme)) }
}

pub fn theme_of(is_selected: bool) -> Theme {
    if is_selected { theme().on_selection() } else { theme() }
}

pub fn end(is_selected: bool) -> Div {
    let theme = theme_of(is_selected);
    div().flex().flex_shrink_0().items_center().gap_1().text_xs().text_color(rgba(theme.muted))
}

pub fn choice(value: String, color: Option<u32>, is_selected: bool) -> Div {
    let color = color.map(|color| swatch(color, 14., 4.));
    end(is_selected).children(color).child(value).child(symbol("chevrons-up-down").size(px(12.)))
}

pub fn open(value: String, is_selected: bool) -> Div {
    end(is_selected).child(value).child(symbol("chevron-right").size(px(14.)))
}

pub fn field(text: &'static str, is_active: bool, is_selected: bool) -> Div {
    let theme = theme_of(is_selected);
    let (border, text_color) = if is_active { (theme.accent, theme.text) } else { (theme.line, theme.faint) };
    let field = div().h(px(22.)).px_2().flex().items_center().rounded(px(6.)).border_1();
    end(is_selected).child(field.border_color(rgba(border)).text_color(rgba(text_color)).child(text))
}

pub fn pressed(names: &str, is_selected: bool) -> Div {
    let theme = theme_of(is_selected);
    let keys = names.split(" + ").map(|name| key(name.to_string(), theme)).collect::<Vec<_>>();
    end(is_selected).children(keys)
}

pub fn entry(at: usize, name: String, color: Option<u32>, is_current: bool, is_selected: bool) -> Stateful<Div> {
    let theme = theme().on_menu(is_selected);
    let check = is_current.then(|| symbol("check").size(px(14.)).text_color(rgba(theme.muted)));
    let color = color.map(|color| swatch(color, 16., 4.));
    popup_line(is_selected).id(("entry", at)).children(color).child(div().flex_1().child(name)).children(check)
}
