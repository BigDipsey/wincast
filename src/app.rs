use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::ui::theme::{BG, CORNER, HEIGHT, LINE, WIDTH};

type Opened = gpui_kit::Result<(AnyWindowHandle, Entity<Blank>)>;

pub fn run() {
    gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        Theme::global_mut(cx).tokens.background = transparent_black().into();
        open_window(cx).detach();
    });
}

fn open_window(cx: &mut App) -> Task<Opened> {
    let options = WindowOptions {
        titlebar: None,
        window_bounds: Some(WindowBounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx)),
        kind: WindowKind::PopUp,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    };
    gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Blank))
}

struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().rounded(px(CORNER)).bg(rgba(BG)).border_1().border_color(rgba(LINE))
    }
}
