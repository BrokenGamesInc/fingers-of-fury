mod frame;

use std::io::Write;

use game_core::{FIRST, Finger, Key, Lesson, LessonId, letter_of};

pub(crate) use frame::{Frame, draw};

#[doc = "Writes the lines that tell the player which keys do what."]
pub(crate) fn help(out: &mut impl Write) -> std::io::Result<()> {
    for line in game_shell::HELP {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

#[doc = "Writes one frame of the lesson."]
pub(crate) fn report(out: &mut impl Write, view: &Frame) -> std::io::Result<()> {
    if view.stage == "done" {
        return report_done(out, view);
    }
    report_key(out, view)?;
    report_run(out, view)
}

#[doc = "Writes the closing line: the lesson passed and the score it reached."]
fn report_done(out: &mut impl Write, view: &Frame) -> std::io::Result<()> {
    writeln!(out, "lesson passed, score {}", view.accuracy)
}

#[doc = "Writes the running line: the stage, the score, the streak and the taps left."]
fn report_run(out: &mut impl Write, view: &Frame) -> std::io::Result<()> {
    writeln!(
        out,
        "{} score {} streak {} left {}",
        view.stage, view.accuracy, view.streak, view.left
    )
}

#[doc = "Writes the line naming the key to tap and the finger that reaches it."]
fn report_key(out: &mut impl Write, view: &Frame) -> std::io::Result<()> {
    writeln!(
        out,
        "{} step {} tap {} ({})",
        view.stage,
        view.step,
        letter_of(view.asked),
        view.finger
    )
}

#[doc = "The lines of the greeting: the title and every step of the first lesson."]
pub(crate) fn greet(out: &mut impl Write) -> std::io::Result<()> {
    greet_row(out, LessonId::HomeKeys)
}

#[doc = "The lines of the greeting for one lesson: the title and every step it teaches."]
pub(crate) fn greet_row(out: &mut impl Write, id: LessonId) -> std::io::Result<()> {
    writeln!(out, "Finger of Fury")?;
    let lesson = Lesson { id, ..Lesson::new() };
    for step in FIRST..=lesson.steps() {
        greet_step(out, id, step)?;
    }
    Ok(())
}

#[doc = "One line of the greeting: a key and the finger that reaches it."]
fn greet_step(out: &mut impl Write, id: LessonId, step: usize) -> std::io::Result<()> {
    let key = Lesson { id, step, ..Lesson::new() }.key();
    writeln!(out, "{} with the {:?}", letter_of(key), finger_of(key))
}

#[doc = "The finger that reaches a key."]
const fn finger_of(key: Key) -> Finger {
    game_core::finger_of(key)
}
