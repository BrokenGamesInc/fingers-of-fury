#![doc = "The wall as the warm up shows it: one more column breaks after every right tap."]

use game_core::{Lesson, Stage};

#[doc = "The last column that always stands."]
const KEPT: usize = 6;

#[doc = "True while the step is being taught or drilled, before its round opens."]
#[must_use]
pub(crate) const fn warming(lesson: &Lesson) -> bool {
    matches!(lesson.stage, Stage::Teach | Stage::Validate | Stage::Check | Stage::Verify)
}

#[doc = "How many right taps the step has had so far."]
#[must_use]
const fn taps_of(lesson: &Lesson) -> usize {
    match lesson.stage {
        Stage::Teach => 0,
        Stage::Validate => 1,
        Stage::Check => 2,
        _ => 3 + lesson.taps,
    }
}

#[doc = "How many columns of the wall the step has broken, from the left."]
#[must_use]
pub(crate) const fn cleared_of(lesson: &Lesson) -> usize {
    let taps = taps_of(lesson);
    if taps < KEPT { taps } else { KEPT }
}

#[doc = "The seven columns of the wall as the warm up shows them, true where a column stands."]
#[must_use]
pub(crate) fn stood_of(lesson: &Lesson) -> [bool; 7] {
    let gone = cleared_of(lesson);
    std::array::from_fn(|column| column >= gone)
}
