#![doc = "The game executable: a terminal front end over the lesson logic in game-core."]
#![forbid(unsafe_code)]

use std::io::{self, Read, Write};

use game_core::{Key, Progress, next};

#[doc = "The byte of the F key."]
const F: u8 = b'f';

#[doc = "The byte of the J key."]
const J: u8 = b'j';

#[doc = "Maps one console byte to a lesson key, ignoring case."]
#[must_use]
const fn to_key(byte: u8) -> Option<Key> {
    match byte | 0x20 {
        F => Some(Key::F),
        J => Some(Key::J),
        _ => None,
    }
}

#[doc = "The lower-case letter the player must tap next."]
#[must_use]
const fn letter(expected: Option<Key>) -> char {
    match expected {
        Some(Key::J) => 'j',
        _ => 'f',
    }
}

#[doc = "Writes the opening lines of the lesson."]
fn greet(out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "Finger of Fury")?;
    writeln!(out, "Tap F then J, then J then F.")?;
    writeln!(out, "Wrong keys do not count.")
}

#[doc = "Writes one line of the running lesson state."]
fn report(out: &mut impl Write, state: Progress) -> io::Result<()> {
    writeln!(out, "tap {} taps {}", letter(state.expected), state.taps)
}

#[doc = "Reads one console byte, or None at the end of input."]
fn read_byte(input: &mut impl Read) -> io::Result<Option<u8>> {
    let mut byte = [0_u8; 1];
    match input.read(&mut byte)? {
        0 => Ok(None),
        _ => Ok(byte.first().copied()),
    }
}

#[doc = "Applies one console byte to the lesson and reports the new state."]
fn tap(byte: u8, out: &mut impl Write, state: &mut Progress) -> io::Result<()> {
    let Some(key) = to_key(byte) else { return Ok(()) };
    *state = next(state, key);
    report(out, *state)
}

#[doc = "Runs the lesson loop until the console ends."]
fn run(input: &mut impl Read, out: &mut impl Write, state: &mut Progress) -> io::Result<()> {
    greet(out)?;
    report(out, *state)?;
    while let Some(byte) = read_byte(input)? {
        tap(byte, out, state)?;
    }
    Ok(())
}

#[doc = "Starts the game on the console."]
fn main() -> io::Result<()> {
    let mut state = Progress::new();
    let out = io::stdout();
    run(&mut io::stdin(), &mut out.lock(), &mut state)
}
