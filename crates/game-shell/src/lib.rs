#![doc = "The console loop that drives a lesson: read a byte, apply it, draw the frame."]
#![forbid(unsafe_code)]

use std::io::Read;

use game_core::{Command, Lesson, command_of, key_of_byte};

#[doc = "What the console did with one byte."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    #[doc = "The byte named a key of the lesson."]
    Key,
    #[doc = "The byte was not a lesson key, so nothing moved."]
    Ignored,
    #[doc = "The byte asked to start the lesson again."]
    Restart,
    #[doc = "The byte asked what the keys do."]
    Help,
    #[doc = "The console ended, so the loop stops."]
    End,
}

#[doc = "One console byte, or None at the end of input."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the console error when the read fails."]
pub fn read_byte(input: &mut impl Read) -> std::io::Result<Option<u8>> {
    let mut byte = [0_u8; 1];
    match input.read(&mut byte)? {
        0 => Ok(None),
        _ => Ok(byte.first().copied()),
    }
}

#[doc = "The lines that tell the player which keys do what."]
pub const HELP: [&str; 5] = [
    "f j d k s l a teach the home row",
    "r starts the lesson again",
    "? shows these lines",
    "x quits",
    "Ctrl-C quits too",
];

#[doc = "The byte the control key sends: the third control character, what Ctrl-C sends."]
const INTERRUPT: u8 = 0x03;

#[doc = "True when the byte is the one the control key sends."]
#[must_use]
pub const fn interrupt(byte: u8) -> bool {
    byte == INTERRUPT
}

#[doc = "The byte the control key stands for in place of its own command, so the control byte quits."]
#[must_use]
const fn asked_byte(byte: u8) -> u8 {
    if interrupt(byte) { b'x' } else { byte }
}

#[doc = "Applies one console byte to the lesson, ignoring bytes that are not lesson keys."]
pub fn apply(lesson: &mut Lesson, byte: u8) -> Input {
    key_of_byte(byte).map_or(Input::Ignored, |key| {
        lesson.tap(key);
        Input::Key
    })
}

#[doc = "Turns one console byte into the action it stands for: a command, a key, or the end."]
pub fn turn(lesson: &mut Lesson, byte: Option<u8>) -> Input {
    let Some(byte) = byte else { return Input::End };
    match asked_of(byte) {
        Some(Input::End) => Input::End,
        Some(asked) => asked,
        None => apply(lesson, byte),
    }
}

#[doc = "The action a control byte stands for, or None when it is no control byte."]
#[must_use]
const fn asked_of(byte: u8) -> Option<Input> {
    match command_of(asked_byte(byte)) {
        Some(Command::Quit) => Some(Input::End),
        Some(Command::Restart) => Some(Input::Restart),
        Some(Command::Help) => Some(Input::Help),
        Some(Command::None) | None => None,
    }
}

#[doc = "Runs the loop over a console until the console ends, and returns the lesson it reached."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the console error when a read or a draw fails."]
pub fn drive(
    lesson: &mut Lesson,
    input: &mut impl Read,
    mut draw: impl FnMut(Input, &Lesson) -> std::io::Result<()>,
) -> std::io::Result<()> {
    opened(&mut draw, lesson)?;
    running(lesson, input, &mut draw)
}

#[doc = "Reads bytes until the console ends, drawing each frame the byte asks for."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the console error when a read or a draw fails."]
fn running(
    lesson: &mut Lesson,
    input: &mut impl Read,
    draw: &mut impl FnMut(Input, &Lesson) -> std::io::Result<()>,
) -> std::io::Result<()> {
    loop {
        match turn(lesson, read_byte(input)?) {
            Input::Key | Input::Ignored => draw(Input::Key, lesson)?,
            Input::Restart => restarted(lesson, draw)?,
            Input::Help => return drawn(draw, Input::Help, lesson),
            Input::End => return Ok(()),
        }
    }
}

#[doc = "Draws the frame the loop starts on."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the error the draw failed with."]
fn opened(
    draw: &mut impl FnMut(Input, &Lesson) -> std::io::Result<()>,
    lesson: &Lesson,
) -> std::io::Result<()> {
    draw(Input::Key, lesson)
}

#[doc = "Puts the lesson back to the start and draws it again."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the error the draw failed with."]
fn restarted(
    lesson: &mut Lesson,
    draw: &mut impl FnMut(Input, &Lesson) -> std::io::Result<()>,
) -> std::io::Result<()> {
    *lesson = Lesson::new();
    draw(Input::Restart, lesson)
}

#[doc = "Draws one last frame and stops the loop."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the error the draw failed with."]
fn drawn(
    mut draw: impl FnMut(Input, &Lesson) -> std::io::Result<()>,
    asked: Input,
    lesson: &Lesson,
) -> std::io::Result<()> {
    draw(asked, lesson)
}

#[cfg(test)]
mod tests;
