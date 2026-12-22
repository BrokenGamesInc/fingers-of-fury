#![doc = "The pages of the front end, the levels and settings they name, and the key that goes back."]

use game_core::{Key, LessonId};

#[doc = "Which page of the front end the screen shows."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Page {
    #[doc = "The opening menu."]
    #[default]
    Menu,
    #[doc = "The list of levels to choose from."]
    Levels,
    #[doc = "The settings, held between runs."]
    Options,
    #[doc = "The names the game was made for."]
    Credits,
    #[doc = "One lesson, being played."]
    Play,
    #[doc = "How the lesson just played went."]
    Results,
}

#[doc = "The levels the levels page names: the key, the lesson and its name."]
pub(crate) const LEVELS: [(Key, LessonId, &str); 3] = [
    (Key::H, LessonId::HomeKeys, "HOME ROW"),
    (Key::T, LessonId::TopRow, "TOP ROW"),
    (Key::B, LessonId::Last, "BOTTOM ROW"),
];

#[doc = "The two settings the options page names: the key and the name."]
pub(crate) const SETTINGS: [(Key, &str); 2] = [(Key::W, "WINDOW"), (Key::K, "LAYOUT")];

#[doc = "The key that walks a page back to the menu."]
pub(crate) const BACK: Key = Key::M;

#[doc = "What one key does on the levels page."]
#[must_use]
pub(crate) fn level_of_key(key: Key) -> Option<LessonId> {
    LEVELS.iter().find(|(held, _, _)| *held == key).map(|(_, id, _)| *id)
}

#[doc = "What one key does on the options page."]
#[must_use]
pub(crate) fn setting_of_key(key: Key) -> Option<&'static str> {
    SETTINGS.iter().find(|(held, _)| *held == key).map(|(_, name)| *name)
}

#[doc = "True when one key walks the page it is on back to the menu."]
#[must_use]
pub(crate) fn back_of(key: Key) -> bool {
    key == BACK
}
