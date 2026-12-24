use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Launcher, Services};
use crate::features;
use crate::ui;
use crate::ui::theme::{HEIGHT, WIDTH};

type Opened = gpui_kit::Result<(AnyWindowHandle, Entity<Launcher>)>;

pub fn run() {
    gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        cx.bind_keys(ui::key_bindings());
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
    gpui_kit::open_window(options, cx, |window, cx| {
        let services = Services::load();
        let features = features::all(&services);
        cx.new(|cx| Launcher::new(services, features, window, cx))
    })
}
