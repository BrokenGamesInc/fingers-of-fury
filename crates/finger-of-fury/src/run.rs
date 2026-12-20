use game_core::{Bot, GUARD, Lesson, bot_key, bot_play};
use std::io::{Read, Write};
use std::path::Path;

use crate::game::{Frame, draw, greet, greet_row, help, report};
use crate::save::{Progress, read, write};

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
}

#[doc = "The console one run plays on: where the bytes come from and where the frames go."]
struct Console<R, W> {
    #[doc = "Where the next console byte comes from."]
    input: R,
    #[doc = "Where each drawn frame goes."]
    out: W,
}

#[doc = "Where a player's progress is saved, relative to the directory the game runs in."]
#[must_use]
pub(crate) fn save_path() -> &'static Path {
    Path::new(SAVE)
}

#[doc = "The name of the file a player's progress is saved in."]
const SAVE: &str = "save.txt";

#[doc = "The progress a player brings to a run: their saved one, or a fresh one."]
#[must_use]
pub(crate) fn loaded() -> Progress {
    read(save_path()).unwrap_or_default()
}

#[doc = "The lesson a player opens a run on: the one they saved, or the first one."]
#[must_use]
pub(crate) fn resumed() -> Lesson {
    Lesson { id: loaded().lesson, ..Lesson::new() }
}

#[doc = "Runs the lessons the chosen player drives, and draws every frame it reaches."]
pub(crate) fn run(
    player: Player,
    input: &mut impl Read,
    out: &mut impl Write,
) -> std::io::Result<Bot> {
    greet(out)?;
    let mut console = Console { input, out };
    let mut lesson = resumed();
    taught(player, &mut lesson, &mut console)?;
    let reached = lesson;
    let bot = bot_play(reached);
    Ok(bot)
}

#[doc = "Saves a lesson once the player has passed it, keeping the best score a save held."]
fn kept(lesson: &Lesson) {
    if !lesson.passed() {
        return;
    }
    let score = lesson.run.best_streak();
    let held = loaded().better(score);
    write(save_path(), Progress { lesson: lesson.id, score: held }).ok();
}

#[doc = "Drives one lesson, then keeps driving while a passed lesson has one after it."]
fn taught<R, W>(
    player: Player,
    lesson: &mut Lesson,
    console: &mut Console<R, W>,
) -> std::io::Result<()>
where
    R: Read,
    W: Write,
{
    report(&mut console.out, &drawn(lesson))?;
    driven(player, lesson, console)?;
    report(&mut console.out, &drawn(lesson))?;
    kept(lesson);
    let Some(next) = lesson.moved_on() else { return Ok(()) };
    *lesson = next;
    greet_row(&mut console.out, lesson.id)?;
    taught(player, lesson, console)
}

#[doc = "Drives one lesson to its end with the chosen player."]
fn driven<R, W>(
    player: Player,
    lesson: &mut Lesson,
    console: &mut Console<R, W>,
) -> std::io::Result<()>
where
    R: Read,
    W: Write,
{
    let Console { input, out } = console;
    match player {
        Player::Hands => game_shell::drive(lesson, input, |asked, next| shown(asked, next, out)),
        Player::Machine => played(lesson, out),
    }
}

#[doc = "Draws the help lines when the player asked for them, and the frame otherwise."]
fn shown<W>(asked: game_shell::Input, next: &Lesson, out: &mut W) -> std::io::Result<()>
where
    W: Write,
{
    match asked {
        game_shell::Input::Help => help(out),
        _ => report(out, &drawn(next)),
    }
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
