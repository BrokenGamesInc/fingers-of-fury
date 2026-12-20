#![doc = "The game executable: a terminal front end over the lesson logic in game-core."]
#![forbid(unsafe_code)]

mod game;

use std::io::{self, Read, Write};

use game::{Frame, greet, report};
use game_core::Lesson;

#[doc = "Runs the lesson loop until the console ends."]
fn run(input: &mut impl Read, out: &mut impl Write) -> io::Result<()> {
    greet(out)?;
    let mut lesson = Lesson::new();
    report(out, &drawn(&lesson))?;
    game_shell::drive(&mut lesson, input, |next| report(out, &drawn(next)))?;
    report(out, &drawn(&lesson))
}

#[doc = "Starts the game on the console."]
fn main() -> io::Result<()> {
    let out = io::stdout();
    let mut input = io::stdin();
    let mut locked = out.lock();
    run(&mut input, &mut locked)
}

#[doc = "Draws the state one lesson is in."]
#[must_use]
fn drawn(lesson: &Lesson) -> Frame {
    game::draw(lesson)
}

#[cfg(test)]
mod tests;
