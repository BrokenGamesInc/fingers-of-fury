#![forbid(unsafe_code)]
#![doc = "A player who clears a whole maze is paid for it, whatever was gathered last."]

use game_core::maze::{Cell, Grid, Maze};
use game_core::{Board, Game, Key, Past, Scene};
use std::collections::{BTreeSet, VecDeque};

const CLEARED: u32 = 3_000;

#[doc = "A practice round of the maze, which has no spirits."]
fn practising(level: usize) -> Game {
    let past =
        Past { stars: vec![1; level - 1], learned: vec![1; level], seat: 3, ..Past::default() };
    let mut game = Game::returning(5, past);
    game.press(Key::Space);
    game
}

fn maze(game: &Game) -> Option<(&Maze, u32)> {
    let Scene::Arcade(arcade) = game.scene() else { return None };
    let Board::Maze(maze) = &arcade.board else { return None };
    Some((maze, arcade.run.record.score))
}

type Step = (Cell, usize);

fn beside(grid: &Grid, cell: Cell) -> Vec<Step> {
    (0..4).filter(|way| grid.open(cell, *way)).map(|way| (grid.next(cell, way), way)).collect()
}

#[doc = "The first turn of the shortest walk to a mark, past none of the cells to keep off."]
fn toward(grid: &Grid, from: Cell, (goal, shut): (u8, &[u8])) -> Option<usize> {
    let mut seen = BTreeSet::from([from]);
    let mut fresh = |cell: Cell| !shut.contains(&grid.mark(cell)) && seen.insert(cell);
    let mut queue = VecDeque::from(beside(grid, from));
    queue.retain(|(cell, _)| fresh(*cell));
    while let Some((cell, first)) = queue.pop_front() {
        if grid.mark(cell) == goal {
            return Some(first);
        }
        let on = beside(grid, cell).into_iter().filter(|(next, _)| fresh(*next));
        queue.extend(on.map(|(next, _)| (next, first)));
    }
    None
}

#[doc = "Every lamp first, then the lanterns, and never the way out."]
fn way_on(maze: &Maze) -> Option<usize> {
    let lamps = toward(&maze.grid, maze.hero.cell, (b'.', b"o-"));
    lamps.or_else(|| toward(&maze.grid, maze.hero.cell, (b'o', b"-")))
}

fn steer(game: &mut Game) {
    let Some((held, _)) = maze(game).filter(|(maze, _)| maze.ready == 0) else { return };
    let turn = way_on(held).filter(|way| held.next.or(held.hero.way) != Some(*way));
    for key in turn.and_then(|way| held.turns.get(way)).cloned().unwrap_or_default() {
        game.press(Key::Letter(key));
    }
}

#[doc = "The points the last pickup brought, and its mark."]
fn last_pickup(level: usize) -> (u32, bool) {
    let (mut game, mut before, mut lantern) = (practising(level), 0, false);
    while let Some((maze, score)) = maze(&game) {
        (before, lantern) = (score, !maze.grid.cells.contains(&b'.'));
        steer(&mut game);
        game.tick(10);
    }
    let Scene::Report(report) = game.scene() else { unreachable!("no report") };
    (report.score - before, lantern)
}

#[test]
fn a_maze_cleared_with_a_lantern_pays_as_much_as_one_cleared_with_a_lamp() {
    for level in [1, 3, 5, 7, 9, 11] {
        let (paid, lantern) = last_pickup(level);
        assert!(lantern && paid >= CLEARED, "level {level}: {paid} points, lantern {lantern}");
    }
}
