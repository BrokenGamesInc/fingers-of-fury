#![doc = "A key earns typing credit only for a code the player can see and in the order it is written."]

use crate::cabinet::{arcade, opened};
use game_core::Cabinet::{self, Maze, Wall};
use game_core::{Board, Game, Key};

#[doc = "A game past its title card, ready for keys."]
fn begun(cabinet: Cabinet, start: (u64, usize)) -> Game {
    let mut game = opened(cabinet, start);
    while arcade(&game).is_some_and(|held| held.run.card.is_some()) {
        game.tick(100);
    }
    game
}

#[doc = "The right and the wrong presses of the run."]
fn presses(game: &Game) -> Option<(u32, u32)> {
    let tally = &arcade(game)?.run.record.tally;
    Some((tally.right, tally.wrong))
}

#[doc = "The first key of the code under a falling ball, when its two keys differ."]
fn aimed(game: &mut Game) -> Option<u8> {
    for _ in 0..200 {
        let Board::Wall(wall) = &arcade(game)?.board else { return None };
        if let Some((lane, ..)) = wall.threats().first() {
            let code = wall.lanes.codes.get(*lane)?;
            return code
                .first()
                .copied()
                .filter(|first| code.get(1).is_some_and(|next| next != first));
        }
        game.tick(20);
    }
    None
}

#[test]
fn the_first_key_of_a_brick_dojo_code_typed_twice_is_a_slip() {
    let mut met = (1..20).filter_map(|seed| {
        let mut game = begun(Wall, (seed, 11));
        aimed(&mut game).map(|first| (game, first))
    });
    let (mut game, first) = met.next().expect("a code of two keys under a ball");
    game.press(Key::Letter(first));
    game.press(Key::Letter(first));
    assert_eq!(presses(&game), Some((1, 1)));
}

#[test]
fn a_maze_turn_that_is_not_shown_earns_nothing() {
    let mut met = 0;
    for seed in 1..40 {
        let mut game = begun(Maze, (seed, 1));
        let Some(Board::Maze(maze)) = arcade(&game).map(|held| &held.board) else { continue };
        let shown = |way: &usize| maze.shows(*way);
        let seen: Vec<u8> =
            (0..4).filter(shown).filter_map(|way| maze.turns[way].first().copied()).collect();
        let hidden =
            (0..4).filter(|way| !shown(way)).filter_map(|way| maze.turns[way].first().copied());
        let Some(key) = hidden.into_iter().find(|key| !seen.contains(key)) else { continue };
        met += 1;
        game.press(Key::Letter(key));
        assert_eq!(presses(&game).map(|held| held.0), Some(0), "seed {seed}");
    }
    assert!(met > 0, "no hidden turn was met");
}
