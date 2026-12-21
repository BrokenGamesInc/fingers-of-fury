use game_core::{Key, Lesson, Stage, rows};

#[doc = "What the shell draws for one state of the lesson."]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Frame {
    #[doc = "The line naming the stage the player is in."]
    pub stage: &'static str,
    #[doc = "The step of the lesson the frame is for."]
    pub step: usize,
    #[doc = "The key to tap."]
    pub asked: Key,
    #[doc = "The finger that reaches the key the frame asks for."]
    pub finger: String,
    #[doc = "Taps the step's drill still needs."]
    pub left: usize,
    #[doc = "Correct taps as a percentage."]
    pub accuracy: u32,
    #[doc = "The longest unbroken run of correct taps."]
    pub streak: u32,
    #[doc = "Letters the catch still has to see, or none when no catch is open."]
    pub words: usize,
}

#[doc = "The frame one lesson draws as, renamed to the catch while a catch is open."]
#[must_use]
pub(crate) fn draw(lesson: &Lesson) -> Frame {
    let frame = built(lesson);
    if lesson.catch_open() { caught(frame) } else { frame }
}

#[doc = "The frame one lesson draws as."]
#[must_use]
fn built(lesson: &Lesson) -> Frame {
    let base = Frame { stage: stage_of(lesson), step: lesson.step, ..asked(lesson) };
    named(&base, lesson)
}

#[doc = "The half of the frame that names the key to tap."]
#[must_use]
fn asked(lesson: &Lesson) -> Frame {
    Frame { asked: lesson.asks(), ..scored(lesson) }
}

#[doc = "The frame with the finger that reaches the key it asks for."]
#[must_use]
fn named(base: &Frame, lesson: &Lesson) -> Frame {
    let finger = reached(lesson);
    Frame { finger, ..*base }
}

#[doc = "The finger that reaches the key the frame asks for."]
#[must_use]
fn reached(lesson: &Lesson) -> String {
    format!("{:?}", game_core::finger_of(lesson.asks()))
}

#[doc = "The half of the frame that carries the score."]
#[must_use]
fn scored(lesson: &Lesson) -> Frame {
    Frame {
        left: lesson.left(),
        accuracy: lesson.run.accuracy(),
        streak: lesson.run.best_streak(),
        words: words_left(lesson),
        ..Frame::default()
    }
}

#[doc = "How many letters of the catch are still to come."]
const fn words_left(lesson: &Lesson) -> usize {
    if lesson.catch_open() { rows() - lesson.catch.tap_of() } else { 0 }
}

#[doc = "The stage name for the current state."]
#[must_use]
pub(crate) const fn stage_of(lesson: &Lesson) -> &'static str {
    match lesson.stage {
        Stage::Teach => "teach",
        Stage::Validate => "validate",
        Stage::Check => "check",
        Stage::Verify => "drill",
        _ => stage_of_tail(lesson.stage),
    }
}

#[doc = "The stage name of the stages the first match leaves out."]
#[must_use]
const fn stage_of_tail(stage: Stage) -> &'static str {
    match stage {
        Stage::Game => "game",
        Stage::Score => "score",
        _ => "done",
    }
}

#[doc = "The frame with its stage line renamed to the catch."]
#[must_use]
const fn caught(mut frame: Frame) -> Frame {
    frame.stage = "catch";
    frame
}
