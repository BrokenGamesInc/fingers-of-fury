use game_core::{Bot, GUARD, Lesson, bot_key, bot_play};
use std::io::{Read, Write};

use crate::game::{Frame, draw, greet, help, report};

#[doc = "How the game is driven: by a player on the console, or by the built in bot."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Player {
    #[doc = "A player types the keys."]
    #[default]
    Hands,
    #[doc = "The built in bot plays the lesson."]
    Machine,
}

impl Player {
    #[doc = "The player named by the arguments of one run: `--bot` hands the lesson to the bot."]
    #[must_use]
    pub(crate) fn chosen(args: &[String]) -> Self {
        if args.iter().any(|word| word == "--bot") { Self::Machine } else { Self::Hands }
    }

    #[doc = "The player the command line asks for."]
    #[must_use]
    pub(crate) fn from_args() -> Self {
        Self::chosen(&std::env::args().skip(1).collect::<Vec<String>>())
    }

    #[doc = "Drives one lesson over the console, drawing each frame it reaches."]
    pub(crate) fn drive(self, turn: &mut Turn<impl Read, impl Write>) -> std::io::Result<()> {
        match self {
            Self::Hands => game_shell::drive(&mut turn.lesson, &mut turn.input, |asked, next| {
                shown(asked, next, &mut turn.out)
            }),
            Self::Machine => played(&mut turn.lesson, &mut turn.out),
        }
    }
}

#[doc = "Draws the help lines when the player asked for them, and the frame otherwise."]
fn shown(asked: game_shell::Input, next: &Lesson, out: &mut impl Write) -> std::io::Result<()> {
    match asked {
        game_shell::Input::Help => help(out),
        _ => report(out, &drawn(next)),
    }
}

#[doc = "One lesson and the console it is played on."]
pub(crate) struct Turn<R, W> {
    pub(crate) lesson: Lesson,
    pub(crate) input: R,
    pub(crate) out: W,
}

#[doc = "Runs the lesson the chosen player drives, and draws every frame it reaches."]
pub(crate) fn run(
    player: Player,
    input: &mut impl Read,
    out: &mut impl Write,
) -> std::io::Result<Bot> {
    greet(out)?;
    let mut turn = Turn { lesson: Lesson::new(), input, out };
    report(turn.out, &drawn(&turn.lesson))?;
    player.drive(&mut turn)?;
    report(turn.out, &drawn(&turn.lesson))?;
    Ok(bot_play(turn.lesson))
}

#[doc = "Lets the bot play the lesson, drawing the frame of every tap it makes."]
fn played(lesson: &mut Lesson, out: &mut impl Write) -> std::io::Result<()> {
    let mut guard = 0;
    while !lesson.done() && guard < GUARD {
        let key = bot_key(lesson);
        lesson.tap(key);
        report(out, &drawn(lesson))?;
        guard += 1;
    }
    Ok(())
}

#[doc = "The frame one lesson draws as."]
#[must_use]
fn drawn(lesson: &Lesson) -> Frame {
    draw(lesson)
}
