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

#[doc = "One word of four letters, all on the row it names."]
#[must_use]
const fn word(row: LessonId, letters: [Key; CATCH]) -> Word {
    let [head, body, tail, end] = letters;
    Word { head, body, tail, end, row }
}

#[doc = "The words of the home row catch."]
const HOME_WORDS: [Word; 4] = [
    word(LessonId::HomeKeys, [Key::F, Key::A, Key::S, Key::D]),
    word(LessonId::HomeKeys, [Key::J, Key::K, Key::L, Key::S]),
    word(LessonId::HomeKeys, [Key::D, Key::S, Key::F, Key::K]),
    word(LessonId::HomeKeys, [Key::L, Key::A, Key::J, Key::K]),
];

#[doc = "The words of the top row catch."]
const TOP_WORDS: [Word; 4] = [
    word(LessonId::TopRow, [Key::Q, Key::W, Key::E, Key::R]),
    word(LessonId::TopRow, [Key::T, Key::Y, Key::U, Key::I]),
    word(LessonId::TopRow, [Key::O, Key::P, Key::Q, Key::R]),
    word(LessonId::TopRow, [Key::E, Key::R, Key::T, Key::Y]),
];

#[doc = "The words of the bottom row catch."]
const BOTTOM_WORDS: [Word; 4] = [
    word(LessonId::Last, [Key::Z, Key::X, Key::C, Key::V]),
    word(LessonId::Last, [Key::B, Key::N, Key::M, Key::Z]),
    word(LessonId::Last, [Key::V, Key::B, Key::C, Key::X]),
    word(LessonId::Last, [Key::M, Key::N, Key::Z, Key::X]),
];

#[doc = "The words the catch knows, each drawn from the keys of one row."]
#[must_use]
pub const fn words() -> [Word; 4] {
    HOME_WORDS
}

#[doc = "The words one lesson's catch runs through, drawn from the keys of its own row."]
#[must_use]
pub(crate) const fn words_of(id: LessonId) -> [Word; 4] {
    match id {
        LessonId::TopRow => TOP_WORDS,
        LessonId::Last => BOTTOM_WORDS,
        LessonId::HomeKeys => HOME_WORDS,
    }
}
