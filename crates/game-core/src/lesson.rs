use crate::board::Board;
use crate::round::{round_for, strike, toward};
use crate::score::Run;
use crate::stage::Stage;
use crate::{FIRST, Finger, Key, LessonId, finger_of, learned, row_has, row_step_key, steps_of};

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
}

impl Default for Lesson {
    #[doc = "A lesson that has not been started."]
    fn default() -> Self {
        Self::new()
    }
}

impl Lesson {
    #[doc = "A fresh lesson, at the first step, teaching its key."]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            id: LessonId::HomeKeys,
            step: FIRST,
            stage: Stage::Teach,
            taps: 0,
            run: Run::new(),
            board: Board::new(),
        }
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

    #[doc = "The key to tap now. While the round runs it is the key that steps the paddle onto the ball; otherwise the step's own key."]
    #[must_use]
    pub const fn asked(&self) -> Key {
        if self.stage.playing() { toward(self) } else { self.key() }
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

    #[doc = "True when every step is scored and every round is won."]
    #[must_use]
    pub const fn passed(&self) -> bool {
        self.done() && self.board.won()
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
        self.passed().then(|| fresh_for(id))
    }

    #[doc = "The keys learned by the steps up to and including this one."]
    #[must_use]
    pub fn learned(&self) -> Vec<Key> {
        learned(self.step)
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

    #[doc = "The column the block still standing is over."]
    #[must_use]
    pub const fn ball_column(&self) -> i32 {
        self.board.ball.column
    }

    #[doc = "One key press: drills, plays the round, or walks the step on."]
    pub fn tap(&mut self, key: Key) {
        if self.stage.drilling() {
            drill(self, key);
        } else if self.stage.playing() {
            play(self, key);
        } else {
            teach(self, key);
        }
    }
}

#[doc = "A fresh lesson of its own, for the lesson that follows a passed one."]
#[must_use]
const fn fresh_for(id: LessonId) -> Lesson {
    Lesson { id, ..Lesson::new() }
}

#[doc = "The key one step of one lesson teaches, taken from the row that lesson works."]
#[must_use]
const fn row_key(id: LessonId, step: usize) -> Key {
    row_step_key(id, step)
}

#[doc = "Scores one learning tap: a right key walks the step on, a wrong one counts a miss."]
fn teach(lesson: &mut Lesson, key: Key) {
    if key != lesson.key() {
        wrong(lesson);
        return;
    }
    lesson.run = lesson.run.hit();
    next_stage(lesson);
}

#[doc = "Scores one tap on the wrong key, which breaks the streak and holds the step."]
const fn wrong(lesson: &mut Lesson) {
    lesson.run = lesson.run.miss();
}

#[doc = "Counts one correct drill tap, and opens the round when the count is met."]
fn drill(lesson: &mut Lesson, key: Key) {
    if key == lesson.key() {
        counted(lesson);
    } else {
        wrong(lesson);
    }
}

#[doc = "Counts one correct drill tap and opens the round once the count is met."]
const fn counted(lesson: &mut Lesson) {
    lesson.run = lesson.run.hit();
    lesson.taps += 1;
    if STEP_TAPS <= lesson.taps {
        open_round(lesson);
    }
}

#[doc = "Opens the step's round and puts the round's board under the player."]
const fn open_round(lesson: &mut Lesson) {
    lesson.stage = Stage::Game;
    lesson.board = round_for(lesson.step);
}

#[doc = "Plays one round tap, scores it, and closes the step when the round ends."]
const fn play(lesson: &mut Lesson, key: Key) {
    let (board, hit) = strike(&lesson.board, key);
    lesson.board = board;
    lesson.run = if hit { lesson.run.hit() } else { lesson.run.miss() };
    close_step(lesson);
}

#[doc = "Ends the step's round: a clear wall scores the step, a lost ball sends it back to the drill."]
const fn close_step(lesson: &mut Lesson) {
    if lesson.board.won() {
        lesson.stage = Stage::Score;
    } else if lesson.board.lost() {
        retry_step(lesson);
    }
}

#[doc = "Sends a step whose ball was lost back to its drill, with a fresh round."]
const fn retry_step(lesson: &mut Lesson) {
    lesson.stage = Stage::Verify;
    lesson.taps = 0;
    lesson.board = round_for(lesson.step);
}

#[doc = "Walks the step to the next stage, or on to the next step when the step is closed."]
const fn next_stage(lesson: &mut Lesson) {
    if matches!(lesson.stage, Stage::Score) {
        score_step(lesson);
        return;
    }
    lesson.stage = lesson.stage.onward();
}

#[doc = "Scores the closed step: the round already scored its taps, so this only opens the next step."]
const fn score_step(lesson: &mut Lesson) {
    if last_step(lesson) <= lesson.step {
        lesson.stage = Stage::Done;
        return;
    }
    step_on(lesson);
}

#[doc = "The last step the lesson teaches, taken from its own row."]
#[must_use]
const fn last_step(lesson: &Lesson) -> usize {
    steps_of(lesson.id)
}

#[doc = "Opens the step that follows, with a clean drill and a fresh board."]
const fn step_on(lesson: &mut Lesson) {
    lesson.step += 1;
    lesson.stage = Stage::Teach;
    lesson.taps = 0;
    lesson.board = Board::new();
}
