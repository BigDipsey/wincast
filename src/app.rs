use std::time::Duration;

use async_channel::Receiver;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Launcher, Services};
use crate::features;
use crate::platform;
use crate::platform::{LAUNCHER, Signal};
use crate::ui;
use crate::ui::theme::{load_theme, theme};

const RESPONSES: usize = 10;
const RESPONSE_PAUSE: Duration = Duration::from_millis(20);

type Opened = gpui_kit::Result<(AnyWindowHandle, Entity<Launcher>)>;

pub fn run(is_hidden: bool, wants_setup: bool, signals: Receiver<Signal>) {
    platform::application().with_assets(gpui_kit::assets::AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        cx.bind_keys(ui::key_bindings());
        if let Err(error) = load_theme(cx) {
            eprintln!("{error}");
        }
        let opening = open_window(is_hidden, cx);
        watch(opening, wants_setup, signals, cx);
        cx.on_app_quit(|_| {
            let _ = platform::set_win_key(false);
            async {}
        })
        .detach();
    });
}

fn open_window(is_hidden: bool, cx: &mut App) -> Task<Opened> {
    let options = WindowOptions {
        titlebar: None,
        window_bounds: Some(WindowBounds::centered(None, theme().size(), cx)),
        kind: platform::window_kind(),
        app_id: Some("wincast".to_string()),
        window_decorations: Some(platform::window_decorations()),
        show: !is_hidden,
        focus: !is_hidden,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    };
    gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_window_title(LAUNCHER);
        platform::prepare_window(window, is_hidden, theme().size(), theme().spot);
        let services = Services::load();
        let features = features::all(&services);
        cx.new(|cx| Launcher::new(services, features, window, cx))
    })
}

fn watch(opening: Task<Opened>, wants_setup: bool, signals: Receiver<Signal>, cx: &mut App) {
    cx.spawn(async move |cx| {
        let (window, launcher) = match opening.await {
            Ok(opened) => opened,
            Err(error) => {
                platform::show_error(&format!("WinCast could not open its window.\n\n{error:#}"));
                cx.update(|cx| cx.quit());
                return;
            }
        };
        if wants_setup {
            let start = |launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>| {
                launcher.run_by_name(features::SETUP, window, cx);
            };
            let _ = window.update(cx, |_, window, cx| launcher.update(cx, |launcher, cx| start(launcher, window, cx)));
        }
        while let Ok(signal) = signals.recv().await {
            let _ = window
                .update(cx, |_, window, cx| launcher.update(cx, |launcher, cx| react(launcher, &signal, window, cx)));
            if let Signal::Toggle(answer) = signal {
                prove_response(cx).await;
                let _ = answer.send(());
            }
        }
    })
    .detach();
}

async fn prove_response(cx: &AsyncApp) {
    for _ in 0..RESPONSES {
        cx.background_executor().timer(RESPONSE_PAUSE).await;
    }
}

fn react(launcher: &mut Launcher, signal: &Signal, window: &mut Window, cx: &mut Context<Launcher>) {
    let name = match signal {
        Signal::Hotkey(id) => launcher.services.hotkeys.borrow().name(*id).map(str::to_string),
        Signal::WinKey | Signal::Toggle(_) => Some(LAUNCHER.to_string()),
    };
    match name.as_deref() {
        None => {}
        Some(LAUNCHER) if platform::is_focused(window) => {
            if !launcher.screen.clone().is_some_and(|screen| screen.hotkey(cx)) {
                launcher.hide(window);
            }
        }
        Some(LAUNCHER) => {
            platform::remember_window();
            launcher.open(window, cx);
        }
        Some(name) => {
            platform::remember_window();
            launcher.run_by_name(name, window, cx);
        }
    }
}
