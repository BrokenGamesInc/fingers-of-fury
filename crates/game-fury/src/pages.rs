#![doc = "The five pages of the front end, and the one key press each one takes."]

use game_core::{Key, LessonId};

#[doc = "Which page of the front end the screen shows."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Page {
    #[doc = "The opening menu."]
    #[default]
    Menu,
    #[doc = "The list of levels to choose from."]
    Levels,
    #[doc = "The four settings, held between runs."]
    Options,
    #[doc = "The names the game was made for."]
    Credits,
    #[doc = "One lesson, being played."]
    Play,
}

#[doc = "The key one place of the levels page's touch boxes stands for."]
#[must_use]
pub(crate) const fn level_key(at: usize) -> Key {
    match at {
        1 => Key::T,
        2 => Key::B,
        _ => Key::H,
    }
}

#[doc = "What one key does on the levels page."]
#[must_use]
pub(crate) const fn level_of_key(key: Key) -> Option<LessonId> {
    match key {
        Key::H => Some(LessonId::HomeKeys),
        Key::T => Some(LessonId::TopRow),
        Key::B => Some(LessonId::Last),
        _ => None,
    }
}

#[doc = "The setting one place of the options page turns."]
#[must_use]
pub(crate) const fn setting_at(at: usize) -> &'static str {
    match at {
        0 => "SOUND",
        1 => "MUSIC",
        2 => "WINDOW",
        _ => "LAYOUT",
    }
}

#[doc = "The key one place of the options page's touch boxes stands for."]
#[must_use]
pub(crate) fn setting_key(at: usize) -> Key {
    match setting_at(at) {
        "MUSIC" => Key::M,
        "WINDOW" => Key::W,
        "LAYOUT" => Key::K,
        _ => Key::S,
    }
}

#[doc = "What one key does on the options page."]
#[must_use]
pub(crate) const fn setting_of_key(key: Key) -> Option<&'static str> {
    match key {
        Key::S => Some("SOUND"),
        Key::M => Some("MUSIC"),
        Key::W => Some("WINDOW"),
        Key::K => Some("LAYOUT"),
        _ => None,
    }
}

#[doc = "True when one key walks the page it is on back to the menu."]
#[must_use]
pub(crate) fn back_of(key: Key) -> bool {
    key == Key::M
}
