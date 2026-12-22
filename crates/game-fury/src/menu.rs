#![doc = "The six items of the menu, the key each one answers to, and what each one opens."]

use game_core::{Key, LessonId};

#[doc = "The six items the menu names, in the order it reads them."]
pub(crate) const ITEMS: [&str; 6] =
    ["CONTINUE", "NEW GAME", "SELECT LEVEL", "OPTIONS", "CREDITS", "EXIT"];

#[doc = "The three levels the lessons page names, in the order it reads them."]
pub(crate) const LEVELS: [&str; 3] = ["H HOME ROW", "T TOP ROW", "B LAST ROW"];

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
    #[doc = "The four settings."]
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
        "SELECT LEVEL" => Opens::Levels,
        "OPTIONS" => Opens::Options,
        "CREDITS" => Opens::Credits,
        _ => Opens::Quit,
    }
}

#[doc = "The lesson one line of the lessons page names."]
#[must_use]
pub(crate) fn lesson_of(name: &str) -> LessonId {
    match name {
        "T TOP ROW" => LessonId::TopRow,
        "B LAST ROW" => LessonId::Last,
        _ => LessonId::HomeKeys,
    }
}

#[doc = "The key one place of the menu's touch boxes stands for, or none past the last item."]
#[must_use]
pub(crate) const fn key_of_item(at: usize) -> Option<Key> {
    match at {
        0 => Some(Key::C),
        1 => Some(Key::N),
        2 => Some(Key::L),
        3 => Some(Key::O),
        _ => key_of_last(at),
    }
}

#[doc = "The key one place of the menu's touch boxes stands for, on its last two items."]
#[must_use]
const fn key_of_last(at: usize) -> Option<Key> {
    match at {
        4 => Some(Key::R),
        5 => Some(Key::X),
        _ => None,
    }
}

#[doc = "The item one key of the menu stands for, or none for a key it never names."]
#[must_use]
pub(crate) fn item_of(key: game_core::Key) -> Option<&'static str> {
    let letter = game_core::letter_of(key).to_ascii_uppercase();
    ITEMS.iter().copied().find(|one| key_of(one).is_some_and(|at| at == letter))
}

#[doc = "The key each item of the menu answers to, in the order the menu reads them."]
pub(crate) const KEYS: [char; 6] = ['C', 'N', 'L', 'O', 'R', 'X'];

#[doc = "The key one item of the menu answers to, or none past the last item."]
#[must_use]
pub(crate) fn key_of(item: &str) -> Option<char> {
    let at = ITEMS.iter().position(|one| *one == item)?;
    KEYS.get(at).copied()
}
