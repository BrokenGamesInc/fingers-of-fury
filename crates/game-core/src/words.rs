use crate::Key;
use crate::{LessonId, row_has};

#[doc = "How many letters one caught word holds."]
pub const CATCH: usize = 4;

#[doc = "One word the catch asks for, and the row its letters sit on."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Word {
    #[doc = "The first letter of the word."]
    pub head: Key,
    #[doc = "The second letter of the word."]
    pub body: Key,
    #[doc = "The third letter of the word."]
    pub tail: Key,
    #[doc = "The last letter of the word."]
    pub end: Key,
    #[doc = "The row the word's letters sit on."]
    pub row: LessonId,
}

impl Word {
    #[doc = "The four letters of the word, in the order it is written."]
    #[must_use]
    pub const fn letters(&self) -> [Key; CATCH] {
        [self.head, self.body, self.tail, self.end]
    }

    #[doc = "The letter one tap of the word asks for, or None past its last."]
    #[must_use]
    pub const fn asks_at(&self, tap: usize) -> Option<Key> {
        if CATCH <= tap {
            return None;
        }
        Some(self.letter_at(tap))
    }

    #[doc = "The letter the word holds at one tap, counting its four letters in order."]
    #[must_use]
    pub const fn letter_at(&self, tap: usize) -> Key {
        match tap {
            0 => self.head,
            1 => self.body,
            2 => self.tail,
            _ => self.end,
        }
    }

    #[doc = "True when every letter of the word sits on the row the word names."]
    #[must_use]
    pub fn keeps_to(&self) -> bool {
        self.letters().iter().all(|key| row_has(self.row, *key))
    }

    #[doc = "How many letters the word asks for."]
    #[must_use]
    pub const fn taps(&self) -> usize {
        CATCH
    }
}

#[doc = "The words the catch knows, each drawn from the keys of one row."]
#[must_use]
pub const fn words() -> [Word; 4] {
    [
        Word { head: Key::F, body: Key::A, tail: Key::S, end: Key::D, row: LessonId::HomeKeys },
        Word { head: Key::J, body: Key::K, tail: Key::L, end: Key::S, row: LessonId::HomeKeys },
        Word { head: Key::D, body: Key::S, tail: Key::F, end: Key::K, row: LessonId::HomeKeys },
        Word { head: Key::L, body: Key::A, tail: Key::J, end: Key::K, row: LessonId::HomeKeys },
    ]
}
