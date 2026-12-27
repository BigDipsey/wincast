use emojis::{Emoji, Group, SkinTone};
use gpui_kit::{Context, Window};

use crate::core::{Action, Command, Features, Item, ItemHandler, Kind, Launcher, Layout, Page, Services, Setting};
use crate::ui::columns;
use crate::ui::theme::YELLOW;

const NAME: &str = "Emoji";
const TONE: &str = "Emoji skin tone";
const ID: &str = "emoji:";
const ICON: (&str, u32) = ("face-slightly-smiling", YELLOW);
const TONES: [(&str, SkinTone); 6] = [
    ("Default", SkinTone::Default),
    ("Light", SkinTone::Light),
    ("Medium Light", SkinTone::MediumLight),
    ("Medium", SkinTone::Medium),
    ("Medium Dark", SkinTone::MediumDark),
    ("Dark", SkinTone::Dark),
];

pub fn add(features: &mut Features, services: &Services) {
    services.commands.borrow_mut().add(Command::page("Search Emoji & Symbols", ICON, "smiley", NAME));
    let tone = Setting::choice("Clipboard & Emoji", TONE, ICON, &TONES.map(|(name, _)| name));
    services.setting_list.borrow_mut().add(tone);
    features.page(EmojiPage(services.clone()));
    features.handler(Kind::Emoji, EmojiHandler);
}

struct EmojiPage(Services);

impl Page for EmojiPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefixes(&self) -> &'static [&'static str] {
        &["e "]
    }

    fn placeholder(&self) -> &'static str {
        "Search emoji and symbols..."
    }

    fn layout(&self) -> Layout {
        Layout::Grid
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let query = query.trim().to_lowercase();
        let tone = self.tone();
        if query.is_empty() {
            let often = self.0.usage.borrow().top(ID, columns() * 2);
            let often =
                often.iter().filter_map(|text| emojis::get(text)).map(|emoji| row(emoji, tone, "Frequently Used"));
            return often.chain(emojis::iter().map(|emoji| row(emoji, tone, group(emoji.group())))).collect();
        }
        let mut hits: Vec<_> = emojis::iter().filter_map(|emoji| Some((position(emoji, &query)?, emoji))).collect();
        hits.sort_by_key(|(position, _)| *position > 0);
        hits.into_iter().map(|(_, emoji)| row(emoji, tone, "Results")).collect()
    }
}

impl EmojiPage {
    fn tone(&self) -> SkinTone {
        let settings = self.0.settings.borrow();
        let name = settings.get(TONE, TONES[0].0);
        TONES.iter().find(|tone| tone.0 == name).map_or(SkinTone::Default, |tone| tone.1)
    }
}

fn position(emoji: &Emoji, query: &str) -> Option<usize> {
    let names = std::iter::once(emoji.name()).chain(emoji.shortcodes());
    names.filter_map(|name| name.to_lowercase().find(query)).min()
}

fn row(emoji: &'static Emoji, tone: SkinTone, section: &'static str) -> Item {
    let toned = emoji.with_skin_tone(tone).unwrap_or(emoji);
    let item = Item::new(Kind::Emoji, toned.as_str(), format!("{ID}{}", emoji.as_str()));
    Item { section, description: emoji.name().to_string(), ..item }
}

fn group(group: Group) -> &'static str {
    match group {
        Group::SmileysAndEmotion => "Smileys & Emotion",
        Group::PeopleAndBody => "People & Body",
        Group::AnimalsAndNature => "Animals & Nature",
        Group::FoodAndDrink => "Food & Drink",
        Group::TravelAndPlaces => "Travel & Places",
        Group::Activities => "Activities",
        Group::Objects => "Objects",
        Group::Symbols => "Symbols",
        Group::Flags => "Flags",
    }
}

struct EmojiHandler;

impl ItemHandler for EmojiHandler {
    fn primary(&self) -> &'static str {
        "Paste"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn counts_usage(&self) -> bool {
        true
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        launcher.paste(item.name.clone(), window, cx);
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        vec![Action::copy("Copy to Clipboard", item.name.clone())]
    }
}
