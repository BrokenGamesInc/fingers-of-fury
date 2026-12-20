#![doc = "The console loop that drives a lesson: read a byte, apply it, draw the frame."]
#![forbid(unsafe_code)]

use std::io::Read;

use game_core::{Lesson, key_of_byte};

#[doc = "What the console did with one byte."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    #[doc = "The byte named a key of the lesson."]
    Key,
    #[doc = "The byte was not a lesson key, so nothing moved."]
    Ignored,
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

#[doc = "Applies one console byte to the lesson, ignoring bytes that are not lesson keys."]
pub fn apply(lesson: &mut Lesson, byte: u8) -> Input {
    key_of_byte(byte).map_or(Input::Ignored, |key| {
        lesson.tap(key);
        Input::Key
    })
}

#[doc = "Turns one console byte into the lesson action it stands for."]
pub fn turn(lesson: &mut Lesson, byte: Option<u8>) -> Input {
    byte.map_or(Input::End, |first| apply(lesson, first))
}

#[doc = "Runs the loop over a console until the console ends, and returns the lesson it reached."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the console error when a read or a draw fails."]
pub fn drive(
    lesson: &mut Lesson,
    input: &mut impl Read,
    mut draw: impl FnMut(&Lesson) -> std::io::Result<()>,
) -> std::io::Result<()> {
    draw(lesson)?;
    loop {
        match turn(lesson, read_byte(input)?) {
            Input::Key | Input::Ignored => draw(lesson)?,
            Input::End => return Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
