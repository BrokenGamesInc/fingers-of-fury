#![doc = "The walk that taps a lesson to its end, shared by the tests of more than one crate."]

use super::{GUARD, Lesson};

#[doc = "The lesson after every key it asks for is tapped, until it is done or the guard runs out."]
pub(crate) fn walked(mut lesson: Lesson) -> Lesson {
    let mut guard = 0;
    while !lesson.done() && guard < GUARD {
        let key = lesson.asks();
        lesson.tap(key);
        guard += 1;
    }
    lesson
}
