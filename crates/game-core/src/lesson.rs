use crate::board::Board;
use crate::catch::{Catch, catching};
use crate::fresh::{blank, fresh, row_key};
use crate::score::Run;
use crate::scoring::stepped;
use crate::stage::Stage;
use crate::{Finger, Key, LessonId, finger_of, learned_on, row_has, steps_of};

#[doc = "The correct taps one step's drill asks for."]
pub const STEP_TAPS: usize = 5;

#[doc = "The state of the lesson: which step, which stage, and how it has scored."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lesson {
    #[doc = "The lesson being played."]
    pub id: LessonId,
    #[doc = "Which step is being worked, from FIRST to LAST."]
    pub step: usize,
    #[doc = "Which stage of that step the player is in."]
    pub stage: Stage,
    #[doc = "Correct taps in the step so far."]
    pub taps: usize,
    #[doc = "How the player has scored across the whole lesson."]
    pub run: Run,
    #[doc = "The board the step's round is played on."]
    pub board: Board,
    #[doc = "The word catch the last step plays."]
    pub catch: Catch,
}

impl Default for Lesson {
    #[doc = "A fresh lesson, at the first step, teaching its key."]
    fn default() -> Self {
        Self::new()
    }
}

impl Lesson {
    #[doc = "A fresh lesson, at the first step, teaching its key."]
    #[must_use]
    pub const fn new() -> Self {
        blank()
    }

    #[doc = "The key this step teaches."]
    #[must_use]
    pub const fn key(&self) -> Key {
        row_key(self.id, self.step)
    }

    #[doc = "The finger that reaches the key this step teaches."]
    #[must_use]
    pub const fn finger(&self) -> Finger {
        finger_of(self.key())
    }

    #[doc = "The key to tap now. While the catch runs it is the letter the catch waits for, while the round runs it is the key that steps the paddle onto the ball, otherwise the step's own key."]
    #[must_use]
    pub fn asks(&self) -> Key {
        if self.catch_open() {
            self.catch.asks()
        } else if self.stage.playing() {
            crate::round::toward(self)
        } else {
            self.key()
        }
    }

    #[doc = "The taps the step still needs before its drill passes."]
    #[must_use]
    pub const fn left(&self) -> usize {
        STEP_TAPS.saturating_sub(self.taps)
    }

    #[doc = "True when every step has been scored."]
    #[must_use]
    pub const fn done(&self) -> bool {
        matches!(self.stage, Stage::Done)
    }

    #[doc = "True when every step is scored and every round and catch it opened is won."]
    #[must_use]
    pub const fn passed(&self) -> bool {
        self.done() && (self.board.won() || self.catch.passed())
    }

    #[doc = "The lesson that follows this one."]
    #[must_use]
    pub const fn next(&self) -> Option<LessonId> {
        self.id.next()
    }

    #[doc = "The next lesson, when this one has passed and one follows it."]
    #[must_use]
    pub fn moved_on(&self) -> Option<Self> {
        let id = self.next()?;
        self.passed().then(|| fresh(id))
    }

    #[doc = "The keys learned by the steps up to and including this one."]
    #[must_use]
    pub fn learned(&self) -> Vec<Key> {
        learned_on(self.id, self.step)
    }

    #[doc = "How many steps this lesson teaches."]
    #[must_use]
    pub const fn steps(&self) -> usize {
        steps_of(self.id)
    }

    #[doc = "True when the lesson's row holds this key."]
    #[must_use]
    pub fn learns(&self, key: Key) -> bool {
        row_has(self.id, key)
    }

    #[doc = "True when the step the lesson is on is the last one, so it plays the word catch."]
    #[must_use]
    pub const fn catch_open(&self) -> bool {
        self.stage.learning() && steps_of(self.id) <= self.step
    }

    #[doc = "The column the block still standing is over."]
    #[must_use]
    pub const fn ball_column(&self) -> i32 {
        self.board.ball.column
    }

    #[doc = "One key press: catches a letter, drills, plays the round, or walks the step on."]
    pub fn tap(&mut self, key: Key) {
        if self.done() {
            return;
        }
        if self.catch_open() {
            catching(self, key);
        } else {
            stepped(self, key);
        }
    }
}
