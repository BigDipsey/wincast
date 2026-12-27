use std::rc::Rc;

use gpui_kit::{Context, Window};

use crate::core::{Features, FixedItems, Item, ItemHandler, Kind, Launcher, Services, Setting};
use crate::platform::{Placement, WindowAction, WindowControl, window_control};
use crate::ui::theme::CYAN;

const SETTING: &str = "Window management";
const THIRD: f64 = 1. / 3.;

pub fn add(features: &mut Features, services: &Services) {
    let actions = ACTIONS.iter().map(|(name, icon, words, _)| Item {
        setting: Some(SETTING),
        ..Item::builtin(Kind::Window, name, (icon, CYAN), words)
    });
    services.catalog.borrow_mut().add(FixedItems(actions.collect()));
    services.setting_list.borrow_mut().add(
        Setting::switch("Window Management", SETTING, ("panel-left", CYAN))
            .main()
            .explain("Move windows to halves, corners and other screens")
            .off(),
    );
    features.handler(Kind::Window, WindowHandler(window_control()));
}

struct WindowHandler(Rc<dyn WindowControl>);

impl ItemHandler for WindowHandler {
    fn primary(&self) -> &'static str {
        "Move Window"
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        if let Some((.., action)) = ACTIONS.iter().find(|row| row.0 == item.name) {
            launcher.finish(self.0.run(*action), window, cx);
        }
    }
}

const fn part(left: f64, top: f64, right: f64, bottom: f64) -> WindowAction {
    WindowAction::Place(Placement::Part { left, top, right, bottom })
}

const ACTIONS: [(&str, &str, &str, WindowAction); 26] = [
    ("Left Half", "panel-left", "links", part(0., 0., 0.5, 1.)),
    ("Right Half", "panel-right", "rechts", part(0.5, 0., 1., 1.)),
    ("Top Half", "panel-top", "oben", part(0., 0., 1., 0.5)),
    ("Bottom Half", "panel-bottom", "unten", part(0., 0.5, 1., 1.)),
    ("Top Left Quarter", "grid-2x2", "ecke", part(0., 0., 0.5, 0.5)),
    ("Top Right Quarter", "grid-2x2", "ecke", part(0.5, 0., 1., 0.5)),
    ("Bottom Left Quarter", "grid-2x2", "ecke", part(0., 0.5, 0.5, 1.)),
    ("Bottom Right Quarter", "grid-2x2", "ecke", part(0.5, 0.5, 1., 1.)),
    ("First Third", "columns-3", "drittel", part(0., 0., THIRD, 1.)),
    ("Center Third", "columns-3", "drittel", part(THIRD, 0., 2. * THIRD, 1.)),
    ("Last Third", "columns-3", "drittel", part(2. * THIRD, 0., 1., 1.)),
    ("First Two Thirds", "columns-2", "drittel", part(0., 0., 2. * THIRD, 1.)),
    ("Last Two Thirds", "columns-2", "drittel", part(THIRD, 0., 1., 1.)),
    ("Maximize", "maximize", "fullscreen gross", WindowAction::Maximize),
    ("Almost Maximize", "maximize-2", "gross", part(0.05, 0.05, 0.95, 0.95)),
    ("Maximize Height", "move-vertical", "", WindowAction::Place(Placement::FullHeight)),
    ("Maximize Width", "move-horizontal", "", WindowAction::Place(Placement::FullWidth)),
    ("Reasonable Size", "app-window", "", WindowAction::Place(Placement::ReasonableSize)),
    ("Center", "focus", "mitte", WindowAction::Place(Placement::Center)),
    ("Center Half", "square-split-horizontal", "mitte", part(0.25, 0., 0.75, 1.)),
    ("Make Larger", "expand", "grösser", WindowAction::Place(Placement::Resize(0.05))),
    ("Make Smaller", "shrink", "kleiner", WindowAction::Place(Placement::Resize(-0.05))),
    ("Minimize", "minimize-2", "hide", WindowAction::Minimize),
    ("Restore Window", "undo-2", "zurück", WindowAction::Restore),
    ("Move to Next Display", "monitor-up", "bildschirm monitor", WindowAction::NextDisplay),
    ("Move to Previous Display", "monitor-down", "bildschirm monitor", WindowAction::PreviousDisplay),
];
