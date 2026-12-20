#![doc = "The world cucumber hands to each step, and the helpers the steps share."]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]

use cucumber::World;
use game_core::{Board, Key, LAST, Lesson, Run, Stage, step_key};

#[doc = "The world cucumber hands to each step; it carries the state under test."]
#[derive(Debug, Default, World)]
pub(crate) struct GameState {
    #[doc = "The lesson under test."]
    pub(crate) lesson: Lesson,
    #[doc = "The run of taps scored so far."]
    pub(crate) run: Run,
    #[doc = "The score of the run."]
    pub(crate) score: u32,
    #[doc = "The accuracy of the run."]
    pub(crate) accuracy: u32,
    #[doc = "The longest unbroken run of correct taps."]
    pub(crate) best: u32,
    #[doc = "The key the lesson asks for."]
    pub(crate) asked: Key,
    #[doc = "The stage the lesson stands in."]
    pub(crate) stage: Stage,
    #[doc = "The step the lesson is on."]
    pub(crate) step: usize,
    #[doc = "The keys the player has learned."]
    pub(crate) taught: Vec<Key>,
    #[doc = "The board under test."]
    pub(crate) board: Board,
    #[doc = "The paddle column before the tap."]
    pub(crate) paddle: i32,
    #[doc = "The ball column before the tap."]
    pub(crate) ball: i32,
    #[doc = "The lives before the ball fell."]
    pub(crate) lives: i32,
    #[doc = "The column the paddle cleared."]
    pub(crate) cleared: i32,
}

#[doc = "The key the lesson asks for."]
#[must_use]
pub(crate) const fn asked_key(lesson: &Lesson) -> Key {
    lesson.asked()
}

#[doc = "The keys the player has learned by the step the lesson is on."]
#[must_use]
pub(crate) fn taught_now(lesson: &Lesson) -> Vec<Key> {
    lesson.learned()
}

#[doc = "A lesson that has worked through every step."]
#[must_use]
pub(crate) fn finished_lesson() -> Lesson {
    let mut lesson = Lesson::new();
    let mut guard = 0;
    while !lesson.done() && guard < LAST * 20 {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    lesson
}

#[doc = "A lesson at the first step, in the given stage."]
#[must_use]
pub(crate) const fn at_stage(stage: Stage) -> Lesson {
    Lesson { stage, ..Lesson::new() }
}

#[doc = "The key one step teaches."]
#[must_use]
pub(crate) const fn step_of(step: usize) -> Key {
    step_key(step)
}
