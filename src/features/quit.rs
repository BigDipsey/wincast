use crate::core::{Action, ActionProvider, Command, Features, Item, Services};
use crate::ui::theme::RED;

const NAME: &str = "Quit WinCast";
const ICON: &str = "circle-x";

pub fn add(features: &mut Features, services: &Services) {
    let command = Command::new(NAME, (ICON, RED), "beenden exit", |_, _, _, cx| cx.quit());
    services.commands.borrow_mut().add(command.not_suggested());
    features.app_actions(QuitAction);
}

struct QuitAction;

impl ActionProvider for QuitAction {
    fn actions(&self, _: Option<&Item>) -> Vec<Action> {
        vec![Action::new(NAME, ICON, |_, _, cx| cx.quit())]
    }
}
