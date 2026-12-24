#![forbid(unsafe_code)]
#![doc = "The rules that make each mini game its own: what pays, what hurts and what a boss takes."]

mod cabinet;
mod slips;

use cabinet::{Hands, SEEDS, SHARP, arcade, opened, play};
use game_core::maze::{Habit, Maze};
use game_core::raid::{Mood, Raid};
use game_core::wall::Wall;
use game_core::{Arcade, Board, Burst, Cabinet, FURY, Game, Key};

const fn wall(arcade: &Arcade) -> Option<&Wall> {
    if let Board::Wall(wall) = &arcade.board { Some(wall) } else { None }
}

const fn raid(arcade: &Arcade) -> Option<&Raid> {
    if let Board::Raid(raid) = &arcade.board { Some(raid) } else { None }
}

const fn maze(arcade: &Arcade) -> Option<&Maze> {
    if let Board::Maze(maze) = &arcade.board { Some(maze) } else { None }
}

const LATE: Hands = Hands { reaction: 900, ..SHARP };

fn until(cabinet: Cabinet, level: usize, ready: impl Fn(&Arcade) -> bool) -> Game {
    typed_until((cabinet, level), SHARP, ready)
}

fn typed_until(
    (cabinet, level): (Cabinet, usize),
    hands: Hands,
    ready: impl Fn(&Arcade) -> bool,
) -> Game {
    for seed in SEEDS {
        let mut game = opened(cabinet, (seed, level));
        if play(&mut game, hands, &ready).is_none() {
            return game;
        }
    }
    unreachable!("it never happened")
}

fn unleashed(cabinet: Cabinet) -> (Game, Game) {
    let full = |arcade: &Arcade| arcade.run.record.fury >= FURY && arcade.run.card.is_none();
    let before = until(cabinet, 2, full);
    let mut after = before.clone();
    after.press(Key::Space);
    assert_eq!(arcade(&after).map(|arcade| arcade.run.record.fury), Some(0), "{cabinet:?}");
    (before, after)
}

#[test]
fn fury_burns_every_ball_through_the_bricks() {
    let (_, after) = unleashed(Cabinet::Wall);
    let wall = arcade(&after).and_then(wall);
    assert!(wall.is_some_and(|wall| wall.balls.iter().all(|ball| ball.burning >= 12)));
}

#[test]
fn fury_knocks_out_every_raider_with_a_code_and_every_bomb() {
    let (before, after) = unleashed(Cabinet::Raid);
    let left = |game: &Game| arcade(game).and_then(raid).map_or(0, |raid| raid.raiders.len());
    assert!(left(&after) < left(&before), "{} {}", left(&after), left(&before));
    assert!(arcade(&after).and_then(raid).is_some_and(|raid| raid.bombs.is_empty()));
}

#[test]
fn fury_sends_every_spirit_home() {
    let (_, after) = unleashed(Cabinet::Maze);
    let maze = arcade(&after).and_then(maze);
    assert!(maze.is_some_and(|maze| maze.spirits.iter().all(|held| held.wait > 0)));
}

#[test]
fn a_crow_hit_low_in_its_dive_pays_three_times() {
    let paid = |arcade: &Arcade| {
        let close = arcade.run.sparks.iter().find(|spark| spark.burst == Burst::Close);
        close.is_some_and(|spark| spark.points >= 450)
    };
    typed_until((Cabinet::Raid, 3), LATE, paid);
}

#[test]
fn a_crow_leaves_the_ranks_and_dives() {
    until(Cabinet::Raid, 3, |arcade| {
        let dives = |raid: &Raid| raid.raiders.iter().any(|held| held.mood != Mood::Marching);
        raid(arcade).is_some_and(dives)
    });
}

#[doc = "The code of the dragon's head while scales are left, and its code once it is alone."]
fn head(arcade: &Arcade) -> Option<(bool, usize)> {
    let raid = raid(arcade).filter(|_| arcade.run.boss())?;
    let held = raid.raiders.first().filter(|held| held.home.0 == 0)?;
    Some((raid.raiders.len() == 1, held.code.len()))
}

#[test]
fn the_head_of_the_dragon_falls_last_and_to_five_letters() {
    for (level, seed) in
        [1, 2, 5, 9, 15].into_iter().flat_map(|level| [1, 22].map(|at| (level, at)))
    {
        let mut finished = false;
        play(&mut opened(Cabinet::Raid, (seed, level)), SHARP, |arcade| {
            if let Some((alone, letters)) = head(arcade) {
                assert_eq!(letters, if alone { 5 } else { 0 }, "level {level} seed {seed}");
                finished |= alone;
            }
            arcade.run.stage > 0
        });
        assert!(finished, "level {level} seed {seed}: the head was never alone");
    }
}

fn lamps(game: &Game) -> usize {
    let lit = |maze: &Maze| maze.grid.cells.iter().filter(|mark| b".o".contains(mark)).count();
    arcade(game).and_then(maze).map_or(0, lit)
}

#[test]
fn a_lantern_frightens_the_spirits() {
    until(Cabinet::Maze, 2, |arcade| maze(arcade).is_some_and(|maze| maze.power > 0));
}

#[test]
fn the_gate_opens_at_half_the_lamps_and_sooner_in_the_first_mazes() {
    for (level, kept) in [(1, 75), (2, 75), (3, 50), (9, 50)] {
        let game = until(Cabinet::Maze, level, |arcade| maze(arcade).is_some_and(|maze| maze.gate));
        let fresh = until(Cabinet::Maze, level, |arcade| arcade.run.card.is_none());
        let [left, all] = [lamps(&game), lamps(&fresh) * kept / 100];
        assert!(left <= all && left + 2 > all, "level {level}: {left} against {all}");
    }
}

fn oni(arcade: &Arcade) -> Option<(u32, u32)> {
    let maze = maze(arcade)?;
    let boss = maze.spirits.iter().find(|held| held.habit == Habit::Oni)?;
    Some((boss.hits, maze.power))
}

#[test]
fn one_lantern_gives_one_hit_on_the_hungry_oni() {
    let game = until(Cabinet::Maze, 8, |arcade| oni(arcade).is_some_and(|(hits, _)| hits == 2));
    assert_eq!(arcade(&game).and_then(oni), Some((2, 0)), "the fright went on after a hit");
}

#[test]
fn a_late_catch_burns_and_pays_more() {
    let game = until(Cabinet::Wall, 3, |arcade| {
        arcade.run.sparks.iter().any(|spark| spark.burst == Burst::Close)
    });
    let burning = arcade(&game)
        .and_then(wall)
        .is_some_and(|wall| wall.balls.iter().any(|ball| ball.burning > 0));
    assert!(burning, "a late catch did not light the ball");
}

#[test]
fn the_guardian_falls_and_the_next_level_opens() {
    let game = until(Cabinet::Wall, 2, |arcade| arcade.run.stage == 1);
    assert_eq!([0, 1, 2].map(|level| game.past().beaten(level)), [false, true, false]);
    assert!(arcade(&game).and_then(wall).is_some_and(|wall| wall.guard.is_none()));
}
