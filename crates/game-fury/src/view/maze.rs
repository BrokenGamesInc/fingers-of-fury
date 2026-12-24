use super::Feel;
use super::tags::{Tag, tag};
use crate::art::{HERO, stamp};
use crate::canvas::{Canvas, area, part, px};
use crate::haunts::{COWED, PEACH, SCARED, SPIRIT, TORII};
use crate::palette::{BAD, CAP, Colour, DIM, GOLD, INK, NIGHT, shaded};
use crate::raiders::ONI;
use game_core::WORLD;
use game_core::maze::{Cell, HIGH, Habit, LONG, Maze, Spirit};

const SIDE: f32 = 14.0;
#[doc = "Up, right, down and left, as the screen has them."]
const PLACES: [(f32, f32); 4] = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)];
const FADING_MS: u32 = 1_800;
const TILES: [Colour; 3] =
    [[0.22, 0.5, 0.36, 1.0], [0.3, 0.38, 0.72, 1.0], [0.68, 0.28, 0.32, 1.0]];

#[doc = "The colour of the walls and whether what blinks is lit."]
#[derive(Debug, Clone, Copy)]
pub(super) struct Look {
    tile: Colour,
    lit: bool,
}

pub(super) fn look(level: usize, feel: Feel) -> Look {
    let tile = TILES.get(level / WORLD).copied().unwrap_or(DIM);
    Look { tile, lit: (feel.clock / 180).is_multiple_of(2) }
}

pub(super) fn maze(canvas: &mut Canvas, maze: &Maze, look: Look) {
    canvas.rect(area(12.0, 38.0, (296.0, 128.0)), NIGHT);
    let cells = (0..HIGH).flat_map(|y| (0..LONG).map(move |x| (x, y)));
    cells.for_each(|cell| place(canvas, (maze, cell), look));
    peach(canvas, maze);
    maze.spirits.iter().rev().for_each(|held| spirit(canvas, held, mood(maze, held, look)));
    fear(canvas, maze);
    hero(canvas, maze);
    labels(canvas, maze);
}

fn middle((x, y): (i32, i32)) -> (f32, f32) {
    let (x, y) = Maze::on_board((x, y));
    (px(x), px(y))
}

fn middle_of((x, y): Cell) -> (f32, f32) {
    middle((x * 1000, y * 1000))
}

fn place(canvas: &mut Canvas, (maze, cell): (&Maze, Cell), look: Look) {
    let (x, y) = middle_of(cell);
    match maze.grid.mark(cell) {
        b'#' => wall(canvas, (maze, cell), look.tile),
        b'.' => canvas.rect(area(x - 1.0, y - 1.0, (2.0, 2.0)), GOLD),
        b'o' => lantern(canvas, (x, y), look.lit),
        b'-' => house(canvas, (x, y), maze.gate && look.lit),
        _ => {}
    }
}

fn house(canvas: &mut Canvas, (x, y): (f32, f32), open: bool) {
    canvas.dyed((&TORII, if open { "y" } else { "r" }), stamp(x - 7.0, y - 6.0, 1.4));
}

fn wall(canvas: &mut Canvas, (maze, cell): (&Maze, Cell), tile: Colour) {
    let (x, y) = middle_of(cell);
    let beside = |way: usize| maze.grid.mark(maze.grid.next(cell, way)) == b'#';
    let reach = |on: bool| if on { SIDE } else { SIDE - 2.0 };
    let right = reach(beside(1) && cell.0 + 1 < LONG);
    canvas.rect(area(x - 6.0, y - 6.0, (right, reach(beside(2)))), shaded(tile, 0.55));
    if !beside(0) {
        canvas.rect(area(x - 6.0, y - 6.0, (right, 3.0)), tile);
    }
}

fn lantern(canvas: &mut Canvas, (x, y): (f32, f32), lit: bool) {
    let glow = if lit { GOLD } else { INK };
    canvas.rect(area(x - 4.0, y - 3.0, (8.0, 6.0)), BAD);
    canvas.rect(area(x - 3.0, y - 4.0, (6.0, 8.0)), BAD);
    canvas.rect(area(x - 1.5, y - 2.0, (3.0, 4.0)), glow);
    canvas.rect(area(x - 2.0, y - 5.5, (4.0, 1.5)), GOLD);
}

fn peach(canvas: &mut Canvas, maze: &Maze) {
    if maze.peach > 0 {
        let (x, y) = middle((LONG / 2 * 1000, (HIGH - 1) * 1000));
        canvas.art(&PEACH, stamp(x - 5.0, y - 5.0, 1.25));
    }
}

const fn hue(habit: Habit) -> &'static str {
    match habit {
        Habit::Hunter | Habit::Oni => "r",
        Habit::Ambusher => "p",
        Habit::Drifter => "o",
        Habit::Shy => "t",
    }
}

#[doc = "How a spirit looks: hunting, afraid, or about to get its courage back."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mood {
    Hunting,
    Afraid,
    Rallying,
}

const fn mood(maze: &Maze, held: &Spirit, look: Look) -> Mood {
    match (maze.power, held.wait) {
        (0, _) | (_, 1..) => Mood::Hunting,
        (..FADING_MS, _) if look.lit => Mood::Rallying,
        _ => Mood::Afraid,
    }
}

fn spirit(canvas: &mut Canvas, held: &Spirit, mood: Mood) {
    let (x, y) = middle(held.mover.spot());
    if held.habit == Habit::Oni {
        return oni(canvas, held, mood);
    }
    canvas.dyed(dress(held.habit, mood), stamp(x - 6.0, y - 6.5, 1.25));
}

const fn dress(habit: Habit, mood: Mood) -> (&'static [&'static str], &'static str) {
    match mood {
        Mood::Hunting => (&SPIRIT, hue(habit)),
        Mood::Afraid => (&SCARED, "h"),
        Mood::Rallying => (&SCARED, "e"),
    }
}

fn oni(canvas: &mut Canvas, held: &Spirit, mood: Mood) {
    let (x, y) = middle(held.mover.spot());
    let face = if mood == Mood::Afraid { &COWED } else { &ONI };
    canvas.art(face, stamp(x - 10.0, y - 10.0, 1.7));
    for hit in 0..u8::try_from(held.hits.min(8)).unwrap_or(0) {
        canvas.rect(area(f32::from(hit).mul_add(4.0, x - 8.0), y - 13.0, (3.0, 2.0)), BAD);
    }
}

fn hero(canvas: &mut Canvas, maze: &Maze) {
    let (x, y) = middle(maze.hero.spot());
    let left = maze.hero.way == Some(3);
    canvas.art(&HERO, stamp(x - 6.6, y - 7.0, 1.1).facing_left(left));
    if let Some((dx, dy)) = maze.next.and_then(|way| PLACES.get(way)) {
        canvas.rect(area(dx.mul_add(9.0, x) - 1.5, dy.mul_add(9.0, y) - 1.5, (3.0, 3.0)), GOLD);
    }
}

#[doc = "A turn that leads off the board is not worth a label; the side gates are in the middle row."]
fn inside(maze: &Maze, way: usize) -> bool {
    let (from, to) = (maze.hero.cell, maze.grid.next(maze.hero.cell, way));
    let through = (to.0 - from.0).abs() > 1;
    (0..HIGH).contains(&to.1) && (!through || to.1 == HIGH / 2)
}

fn labels(canvas: &mut Canvas, maze: &Maze) {
    turns(canvas, maze);
    prey(canvas, maze);
}

fn turns(canvas: &mut Canvas, maze: &Maze) {
    let (x, y) = middle(maze.hero.spot());
    let aside: f32 = if maze.turns.iter().any(|code| code.len() > 1) { 21.0 } else { 17.0 };
    let turns = maze.turns.iter().zip(PLACES).enumerate();
    for (_, (code, (dx, dy))) in turns.filter(|(way, _)| inside(maze, *way)) {
        let at = (aside.mul_add(dx, x), 17.0_f32.mul_add(dy, y - 6.0));
        tag(canvas, Tag { code, typed: &maze.typed, at, urgent: false });
    }
}

fn prey(canvas: &mut Canvas, maze: &Maze) {
    for held in maze.spirits.iter().filter(|held| !held.code.is_empty() && held.wait == 0) {
        let (x, y) = middle(held.mover.spot());
        tag(canvas, Tag { code: &held.code, typed: &maze.typed, at: (x, y - 21.0), urgent: true });
    }
}

#[doc = "How long the spirits stay afraid, along the top of the maze."]
fn fear(canvas: &mut Canvas, maze: &Maze) {
    if maze.power > 0 {
        canvas.rect(area(12.0, 36.0, (296.0, 2.0)), CAP);
        canvas.rect(area(12.0, 36.0, (296.0 * part(maze.power, 7_500), 2.0)), GOLD);
    }
}
