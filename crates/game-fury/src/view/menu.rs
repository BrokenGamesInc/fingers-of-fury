use super::Shown;
use crate::art::{GRUNT, HERO, stamp};
use crate::canvas::{Area, Canvas, area};
use crate::haunts::SPIRIT;
use crate::icons::{GUARDIAN, LIFE, STAR};
use crate::palette::{BAD, CAP, Colour, DIM, GOLD, HILL, INK, NIGHT};
use crate::raiders::{CROW, ONI};
use crate::text::{pen, spelled, width};
use game_core::{Cabinet, STARS, WORLD, keys_of, lesson_count, new_keys, text};

const SIGN: f32 = 78.0;

pub(super) fn menu(canvas: &mut Canvas, shown: &Shown) {
    canvas.text(text("item2"), pen(1.5, GOLD).at(6.0, 5.0));
    total(canvas, shown);
    games(canvas, shown.game.cabinet());
    grid(canvas, shown);
    picked(canvas, shown);
    canvas.centred(text("pick"), pen(1.0, INK).at(0.0, 170.0));
}

fn total(canvas: &mut Canvas, shown: &Shown) {
    let (won, all) = shown.game.past().total();
    let line = format!("{} {won}/{all}", text("stars"));
    canvas.text(&line, pen(1.0, INK).at(314.0 - width(&line, 1.0), 7.0));
}

fn games(canvas: &mut Canvas, picked: Cabinet) {
    for (game, slot) in Cabinet::ALL.into_iter().zip(0_u8..) {
        let count = f32::from(u8::try_from(Cabinet::ALL.len()).unwrap_or(1));
        let left = f32::midpoint(count.mul_add(-SIGN, 320.0), 2.0);
        let at = area(f32::from(slot).mul_add(SIGN, left), 20.0, (SIGN - 2.0, 34.0));
        sign(canvas, at, (game, game == picked));
    }
}

fn sign(canvas: &mut Canvas, at: Area, (game, picked): (Cabinet, bool)) {
    canvas.rect(at, if picked { GOLD } else { CAP });
    let inner = area(at.x + 1.0, at.y + 1.0, (at.wide - 2.0, at.tall - 2.0));
    canvas.rect(inner, if picked { HILL } else { NIGHT });
    picture(canvas, game, (at.x + 26.0, at.y + 2.0));
    let name = text(&format!("game{}", game.number()));
    let x = at.x + (at.wide - width(name, 1.0)) / 2.0;
    canvas.text(name, pen(1.0, if picked { GOLD } else { DIM }).at(x, at.y + 25.0));
}

type Face = (&'static [&'static str], &'static str);

const fn faces(game: Cabinet) -> [Face; 2] {
    match game {
        Cabinet::Fight => [(&HERO, ""), (&GRUNT, "")],
        Cabinet::Wall => [(&GUARDIAN, ""), (&LIFE, "")],
        Cabinet::Raid => [(&CROW, ""), (&ONI, "")],
        Cabinet::Maze => [(&SPIRIT, "t"), (&SPIRIT, "r")],
    }
}

fn picture(canvas: &mut Canvas, game: Cabinet, (x, y): (f32, f32)) {
    for (face, at) in faces(game).into_iter().zip([x - 12.0, x + 18.0]) {
        canvas.dyed(face, stamp(at, y + 2.0, 1.7));
    }
}

fn grid(canvas: &mut Canvas, shown: &Shown) {
    for level in 0..lesson_count() {
        entry(canvas, shown, level);
    }
    for world in 0..lesson_count().div_ceil(WORLD) {
        heading(canvas, world);
    }
}

fn column(world: usize) -> f32 {
    f32::from(u8::try_from(world).unwrap_or(0)).mul_add(106.0, 4.0)
}

fn heading(canvas: &mut Canvas, world: usize) {
    let name = text(&format!("world{world}"));
    let short = name.strip_prefix("THE ").unwrap_or(name);
    canvas.text(short, pen(1.0, GOLD).at(column(world) + 4.0, 59.0));
}

fn label(level: usize) -> String {
    format!("{:>2}  {}", level + 1, spelled(new_keys(level)))
}

fn entry(canvas: &mut Canvas, shown: &Shown, level: usize) {
    let x = column(level / WORLD);
    let y = f32::from(u8::try_from(level % WORLD).unwrap_or(0)).mul_add(12.0, 71.0);
    cursor(canvas, shown.game.lesson() == level, (x, y));
    let (ink, note) = noted(mark(shown, level));
    canvas.text(&label(level), pen(1.0, if note == "!" { INK } else { ink }).at(x + 3.0, y));
    canvas.text(note, pen(1.0, ink).at(x + 76.0, y));
    stars(canvas, shown, (level, (x + 50.0, y)));
}

fn noted(mark: Mark) -> (Colour, &'static str) {
    match mark {
        Mark::Next => (GOLD, text("nextup")),
        Mark::Again => (BAD, "!"),
        Mark::None => (INK, ""),
    }
}

#[doc = "Three stars of the picked game. A level beaten only in another game has one pale star."]
fn stars(canvas: &mut Canvas, shown: &Shown, (level, (mut x, y)): (usize, (f32, f32))) {
    let past = shown.game.past();
    let won = past.stars_of(shown.game.cabinet(), level);
    let elsewhere = u32::from(won == 0 && past.beaten(level));
    for star in 0..STARS {
        canvas.dyed((&STAR, hue(star, (won, elsewhere))), stamp(x, y, 1.0));
        x += 8.0;
    }
}

const fn hue(star: u32, (won, elsewhere): (u32, u32)) -> &'static str {
    match star {
        _ if star < won => "y",
        _ if star < elsewhere => "w",
        _ => "h",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Next,
    Again,
    None,
}

fn mark(shown: &Shown, level: usize) -> Mark {
    let past = shown.game.past();
    if past.suggested(shown.game.cabinet()) == level {
        Mark::Next
    } else if past.habits.needs(level) {
        Mark::Again
    } else {
        Mark::None
    }
}

#[doc = "Why a level is worth playing now."]
fn advice(shown: &Shown, level: usize) -> &'static str {
    let past = shown.game.past();
    match mark(shown, level) {
        _ if past.habits.meets(level) && !past.beaten(level) => text("fornew"),
        Mark::Next => text("fornext"),
        Mark::Again => text("forshaky"),
        Mark::None => "",
    }
}

fn cursor(canvas: &mut Canvas, here: bool, (x, y): (f32, f32)) {
    if here {
        canvas.rect(area(x, y - 2.0, (100.0, 11.0)), CAP);
    }
}

fn best(shown: &Shown, level: usize) -> String {
    match shown.progress.best_of(shown.game.cabinet().slot(level)) {
        0 => String::new(),
        best => format!("   {} {best}", text("best")),
    }
}

fn picked(canvas: &mut Canvas, shown: &Shown) {
    let level = shown.game.lesson();
    let best = best(shown, level);
    let test = if shown.game.past().knows(level) { text("tested") } else { "" };
    let keys = keys_of(level).len();
    let line = format!("{} {}   {keys} KEYS{best}{test}", text("level"), level + 1);
    canvas.centred(&line, pen(1.0, GOLD).at(0.0, 134.0));
    canvas.centred(advice(shown, level), pen(1.0, INK).at(0.0, 146.0));
    canvas.centred(text("flip"), pen(1.0, INK).at(0.0, 158.0));
}
