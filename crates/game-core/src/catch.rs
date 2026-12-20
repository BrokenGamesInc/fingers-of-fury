use crate::Key;
use crate::lesson::Lesson;
use crate::stage::Stage;
use crate::words::{CATCH, Word, words_of};

#[doc = "Plays one letter of the lesson's catch, and closes the step once the catch is caught."]
pub(crate) fn catching(lesson: &mut Lesson, key: Key) {
    let ask = lesson.catch.asks();
    lesson.catch = lesson.catch.tap(key);
    lesson.run = if key == ask { lesson.run.hit() } else { lesson.run.miss() };
    if lesson.catch.over() {
        lesson.stage = Stage::Done;
    }
}

#[doc = "One word the catch asks for, and the row its letters sit on."]
#[doc = "The word the catch is on, the letter it waits for, and how it has scored."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Catch {
    #[doc = "How far through the words the catch has run."]
    pub word: usize,
    #[doc = "How far through the letters of that word the catch has run."]
    pub tap: usize,
    #[doc = "How many letters were caught."]
    pub caught: usize,
    #[doc = "How many letters went past."]
    pub missed: usize,
    #[doc = "The row the catch draws its words from."]
    pub row: crate::LessonId,
}

impl Catch {
    #[doc = "A fresh catch on one row, on the first word of that row."]
    #[must_use]
    pub const fn of(id: crate::LessonId) -> Self {
        Self { word: 0, tap: 0, caught: 0, missed: 0, row: id }
    }

    #[doc = "The words the catch runs through, drawn from the keys of its own row."]
    #[must_use]
    pub const fn words(&self) -> [Word; 4] {
        words_of(self.row)
    }

    #[doc = "The word the catch is on, or a blank word once the run is done."]
    #[must_use]
    pub fn on(&self) -> Word {
        self.words().get(self.word).copied().unwrap_or_default()
    }

    #[doc = "The letter the catch asks for now, which is the letter of the word it is on."]
    #[must_use]
    pub fn asks(&self) -> Key {
        self.on().asks_at(self.tap).unwrap_or_default()
    }

    #[doc = "One tap of the catch: a right letter is caught, a wrong one goes past."]
    #[must_use]
    pub fn tap(self, key: Key) -> Self {
        if key == self.asks() { caught(self) } else { gone(self) }
    }

    #[doc = "True when every letter of every word has had its tap."]
    #[must_use]
    pub const fn over(&self) -> bool {
        self.words().len() * CATCH <= self.tap_of()
    }

    #[doc = "True when the catch ended with every letter caught."]
    #[must_use]
    pub const fn passed(&self) -> bool {
        self.over() && self.missed == 0
    }

    #[doc = "How far through the letters of the run the catch has come."]
    #[must_use]
    pub const fn tap_of(&self) -> usize {
        self.word * CATCH + self.tap
    }
}

#[doc = "Counts one caught letter and moves the catch on to the next letter."]
const fn caught(run: Catch) -> Catch {
    let next = run.tap + 1;
    if next < CATCH {
        Catch { tap: next, caught: run.caught + 1, ..run }
    } else {
        Catch { word: run.word + 1, tap: 0, caught: run.caught + 1, ..run }
    }
}

#[doc = "Counts one letter that went past and moves the catch on to the next letter."]
const fn gone(run: Catch) -> Catch {
    let next = run.tap + 1;
    if next < CATCH {
        Catch { tap: next, missed: run.missed + 1, ..run }
    } else {
        Catch { word: run.word + 1, tap: 0, missed: run.missed + 1, ..run }
    }
}

#[doc = "How many letters the home row catch runs through."]
#[must_use]
pub const fn rows() -> usize {
    Catch::of(crate::LessonId::HomeKeys).words().len() * CATCH
}
