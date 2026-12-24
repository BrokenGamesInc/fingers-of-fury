#![forbid(unsafe_code)]
#![doc = "What a key does on a busy board: it always answers, it is counted once, and it pays only for what it did."]

mod cabinet;
mod slips;

use cabinet::{Hands, SEEDS, SHARP, arcade, opened, play};
use game_core::maze::Maze;
use game_core::wall::{BOARD, Ball, STAFF, Wall};
use game_core::{Arcade, Board, Cabinet, Cue, Game, Key};

const LAZY: Hands = Hands { reaction: 700, ..SHARP };
#[doc = "How far under the staff a ball is lost for good."]
const LOST: i32 = STAFF + 8_000;

const fn maze(arcade: &Arcade) -> Option<&Maze> {
    if let Board::Maze(maze) = &arcade.board { Some(maze) } else { None }
}

const fn wall(arcade: &Arcade) -> Option<&Wall> {
    if let Board::Wall(wall) = &arcade.board { Some(wall) } else { None }
}

fn marks(game: &Game) -> Option<(u32, u32)> {
    arcade(game).map(|arcade| (arcade.run.record.tally.right, arcade.run.record.tally.wrong))
}

#[doc = "The first key of the code of a spirit, and a turn of one key that does not go on with any code."]
fn change_of_mind(maze: &Maze) -> Option<(u8, usize, u8)> {
    let codes = || maze.spirits.iter().map(|held| &held.code).filter(|code| code.len() == 2);
    let first = *codes().next()?.first()?;
    let mut turns = (0..).zip(&maze.turns).filter_map(|(way, code)| Some((way, *code.first()?)));
    let (way, turn) = turns.find(|(_, turn)| codes().all(|code| code[..] != [first, *turn]))?;
    maze.typed.is_empty().then_some((first, way, turn))
}

#[test]
fn a_turn_typed_halfway_a_longer_code_is_made_and_counted_once_as_a_slip() {
    let mut met = 0;
    for seed in SEEDS {
        let mut game = opened(Cabinet::Maze, (seed, 5));
        let planned = |arcade: &Arcade| maze(arcade).and_then(change_of_mind);
        play(&mut game, SHARP, |arcade| planned(arcade).is_some());
        let Some((first, way, turn)) = arcade(&game).and_then(planned) else { continue };
        game.press(Key::Letter(first));
        let before = marks(&game);
        assert_eq!(game.press(Key::Letter(turn)), Some(Cue::Wrong), "seed {seed}");
        assert_eq!(marks(&game), before.map(|(right, wrong)| (right, wrong + 1)), "seed {seed}");
        let held = arcade(&game).and_then(maze);
        let turned = |maze: &Maze| maze.next == Some(way) || maze.hero.way == Some(way);
        assert!(held.is_some_and(|maze| maze.typed.is_empty() && turned(maze)), "seed {seed}");
        met += 1;
    }
    assert!(met >= 3, "it only happened {met} times");
}

fn at_the_exit(arcade: &Arcade) -> bool {
    maze(arcade).is_some_and(|maze| maze.gate && maze.grid.mark(maze.hero.cell) == b'-')
}

#[test]
fn the_hero_leaves_by_any_part_of_the_lit_gate() {
    for (level, seed) in (1..=12).flat_map(|level| [(level, 1), (level, 22)]) {
        let mut game = opened(Cabinet::Maze, (seed, level));
        play(&mut game, SHARP, |arcade| at_the_exit(arcade) || arcade.run.stage > 0);
        let out = arcade(&game).is_none_or(|arcade| !at_the_exit(arcade));
        assert!(out, "level {level} seed {seed}: the hero stands in the gate and stays");
    }
}

#[test]
fn a_ball_that_was_paid_for_always_comes_back() {
    for (level, seed) in (1..=15).flat_map(|level| [(level, 1), (level, 22)]) {
        let lost = |ball: &Ball| ball.claimed && ball.at.1 >= LOST;
        let mut game = opened(Cabinet::Wall, (seed, level));
        let mut all = 0;
        play(&mut game, LAZY, |arcade| {
            all +=
                wall(arcade).map_or(0, |wall| wall.balls.iter().filter(|ball| lost(ball)).count());
            arcade.run.stage > 0
        });
        assert_eq!(all, 0, "level {level} seed {seed}");
    }
}

#[doc = "The key of a ball that has just been lost, while another ball asks for another lane."]
fn too_late(wall: &Wall) -> Option<u8> {
    let count = i32::try_from(wall.lanes.codes.len()).ok()?;
    let gone = wall.balls.iter().find(|ball| ball.at.1 >= LOST && !ball.claimed)?;
    let lane = usize::try_from(gone.at.0 / (BOARD / count)).ok()?;
    let threats = wall.threats();
    let others = !threats.is_empty() && threats.iter().all(|(held, ..)| *held != lane);
    let free = others && wall.drops.is_empty() && wall.lanes.typing.is_none();
    wall.lanes.codes.get(lane)?.first().copied().filter(|_| free)
}

#[test]
fn a_key_a_moment_too_late_for_its_ball_costs_and_pays_nothing() {
    let mut met = 0;
    for (level, seed) in (4..=15).flat_map(|level| SEEDS.map(|seed| (level, seed))) {
        let mut game = opened(Cabinet::Wall, (seed, level));
        let late = |arcade: &Arcade| wall(arcade).and_then(too_late);
        play(&mut game, LAZY, |arcade| late(arcade).is_some());
        let Some(key) = arcade(&game).and_then(late) else { continue };
        let before = marks(&game);
        assert_eq!((game.press(Key::Letter(key)), marks(&game)), (None, before), "level {level}");
        met += 1;
    }
    assert!(met > 5, "it only happened {met} times");
}
