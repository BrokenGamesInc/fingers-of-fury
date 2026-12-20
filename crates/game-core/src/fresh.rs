#![doc = "Building a fresh lesson, for a new run and for the lesson that follows a passed one."]

use crate::lesson::Lesson;
use crate::stage::Stage;
use crate::{Board, Catch, FIRST, Key, LessonId, Run, row_step_key};

#[doc = "The parts every fresh lesson starts from: a clean run and a clean board."]
#[must_use]
pub(crate) const fn parts() -> (Run, Board) {
    (Run::new(), Board::new())
}

#[doc = "A fresh lesson on the home row, which is where a fresh player starts."]
#[must_use]
pub(crate) const fn blank() -> Lesson {
    fresh(LessonId::HomeKeys)
}

#[doc = "A fresh lesson of its own, for the lesson that follows a passed one."]
#[must_use]
pub(crate) const fn fresh(id: LessonId) -> Lesson {
    let (run, board) = parts();
    Lesson { id, step: FIRST, stage: Stage::Teach, taps: 0, run, board, catch: Catch::of(id) }
}

#[doc = "The lesson a player opens a run on: the one they saved, or the first one."]
#[must_use]
pub const fn on(id: LessonId) -> Lesson {
    fresh(id)
}

#[doc = "The key one step of one lesson teaches, taken from the row that lesson works."]
#[must_use]
pub(crate) const fn row_key(id: LessonId, step: usize) -> Key {
    row_step_key(id, step)
}
