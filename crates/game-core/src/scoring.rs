use crate::board::Board;
use crate::catch::Catch;
use crate::lesson::{Lesson, STEP_TAPS};
use crate::round::{played, round_for};
use crate::score::Run;
use crate::stage::Stage;
use crate::{FIRST, Key, LessonId, steps_of};

#[doc = "The lesson with no step named yet, which a fresh lesson fills in."]
#[must_use]
pub(crate) const fn blank() -> Lesson {
    Lesson {
        id: LessonId::HomeKeys,
        step: FIRST,
        stage: Stage::Teach,
        taps: 0,
        run: Run::new(),
        board: Board::new(),
        catch: Catch::new(),
    }
}

#[doc = "Scores one learning tap: a right key walks the step on, a wrong one counts a miss."]
pub(crate) fn teach(lesson: &mut Lesson, key: Key) {
    if key != lesson.key() {
        wrong(lesson);
        return;
    }
    lesson.run = lesson.run.hit();
    onward(lesson);
}

#[doc = "Scores one tap on the wrong key, which breaks the streak and holds the step."]
pub(crate) const fn wrong(lesson: &mut Lesson) {
    lesson.run = lesson.run.miss();
}

#[doc = "Counts one correct drill tap, and opens the round when the count is met."]
pub(crate) fn drill(lesson: &mut Lesson, key: Key) {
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

#[doc = "Walks the step to the next stage, or on to the next step when the step is closed."]
const fn onward(lesson: &mut Lesson) {
    if matches!(lesson.stage, Stage::Score) {
        closing(lesson);
        return;
    }
    lesson.stage = lesson.stage.onward();
}

#[doc = "Scores the closed step: the round already scored its taps, so this only opens the next step."]
const fn closing(lesson: &mut Lesson) {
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

#[doc = "Sends one key press to the part of the step that is open."]
pub(crate) fn stepped(lesson: &mut Lesson, key: Key) {
    if lesson.stage.playing() {
        played(lesson, key);
    } else if lesson.stage.drilling() {
        drill(lesson, key);
    } else {
        teach(lesson, key);
    }
}
