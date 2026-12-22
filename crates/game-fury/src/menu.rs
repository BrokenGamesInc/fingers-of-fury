#![doc = "The six items of the menu, the key each one answers to, and what each one opens."]

use game_core::Key;

#[doc = "The six items the menu names with the key each answers to, in the order it reads them."]
pub(crate) const ITEMS: [(Key, &str); 6] = [
    (Key::C, "CONTINUE"),
    (Key::N, "NEW GAME"),
    (Key::L, "LEVELS"),
    (Key::O, "OPTIONS"),
    (Key::R, "CREDITS"),
    (Key::X, "EXIT"),
];

#[doc = "What one item of the menu opens: a lesson, another page, or nothing at all."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Opens {
    #[doc = "The lesson a save reached, when a save was found."]
    Saved,
    #[doc = "Nothing: a save was not found, so CONTINUE stands for no lesson."]
    #[default]
    None,
    #[doc = "The first lesson, on a fresh run."]
    Fresh,
    #[doc = "The list of levels to choose from."]
    Levels,
    #[doc = "The settings."]
    Options,
    #[doc = "The names the game was made for."]
    Credits,
    #[doc = "The window closes."]
    Quit,
}

#[doc = "What one item of the menu opens, with the save the player has or has not."]
#[must_use]
pub(crate) fn opens_of(item: &str, saved: bool) -> Opens {
    if !saved && item == "CONTINUE" {
        return Opens::None;
    }
    opened_by(item)
}

#[doc = "What the item names on its own, before the save is weighed."]
#[must_use]
fn opened_by(item: &str) -> Opens {
    match item {
        "CONTINUE" => Opens::Saved,
        "NEW GAME" => Opens::Fresh,
        "LEVELS" => Opens::Levels,
        "OPTIONS" => Opens::Options,
        "CREDITS" => Opens::Credits,
        _ => Opens::Quit,
    }
}

#[doc = "The item one key of the menu stands for, or none for a key it never names."]
#[must_use]
pub(crate) fn item_of(key: Key) -> Option<&'static str> {
    ITEMS.iter().find(|(held, _)| *held == key).map(|(_, name)| *name)
}
