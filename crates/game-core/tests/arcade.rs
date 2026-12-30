#![forbid(unsafe_code)]
#![doc = "Simulated players of the mini games: each game must be fair to a beginner, hard to master and safe from mashing."]

mod cabinet;
mod credit;
mod masher;
mod slips;

use cabinet::{Hands, SEEDS, SHARP, arcade, opened, play};
use game_core::Cabinet::{Maze, Raid, Wall};
use game_core::{Arcade, Cabinet, Game, Scene};
use masher::mashed;

const GAMES: [Cabinet; 3] = [Wall, Raid, Maze];
const SLOW: Hands = Hands { reaction: 900, ..SHARP };
const SLOPPY: Hands = Hands { slip: 3, ..SHARP };
const BEGINNER: Hands = Hands { reaction: 1000, slip: 14, ..SHARP };
const TEN_MINUTES: u32 = 600_000;

#[doc = "Runs one check for every seed at the same time and counts those that hold."]
fn holding(check: impl Fn(u64) -> bool + Sync) -> usize {
    std::thread::scope(|scope| {
        let runs = SEEDS.map(|seed| {
            scope.spawn({
                let check = &check;
                move || check(seed)
            })
        });
        runs.into_iter()
            .map(|run| run.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            .filter(|held| *held)
            .count()
    })
}

fn passes(cabinet: Cabinet, start: (u64, usize), hands: Hands) -> bool {
    let mut game = opened(cabinet, start);
    let passed = |arcade: &Arcade| arcade.run.stage > 0;
    play(&mut game, hands, passed)
        .map_or_else(|| arcade(&game).is_some_and(passed), |held| held.passed)
}

fn wins(cabinet: Cabinet, seed: u64, hands: Hands) -> bool {
    let report = play(&mut opened(cabinet, (seed, 15)), hands, |_| false);
    report.is_some_and(|held| held.champion)
}

#[test]
fn a_sharp_player_beats_the_last_boss_of_every_game() {
    for game in GAMES {
        let won = holding(|seed| wins(game, seed, SHARP));
        assert!(won >= 3, "{game:?}: {won} of 5");
    }
}

#[test]
fn a_beginner_passes_the_first_level_but_not_the_last() {
    for game in GAMES {
        let four = |seed| (0..4).filter(|more| passes(game, (seed + more, 1), BEGINNER)).count();
        let passed: usize = SEEDS.iter().map(|seed| four(*seed)).sum();
        let won = holding(|seed| wins(game, seed, BEGINNER));
        assert!(passed > 10 && won == 0, "{game:?}: {passed} of 20 passed, {won} won");
    }
}

#[test]
fn guessing_every_third_key_never_passes() {
    for game in GAMES {
        assert_eq!(holding(|seed| passes(game, (seed, 1), SLOPPY)), 0, "{game:?}");
    }
    assert_eq!(holding(|seed| passes(Maze, (seed, 2), SLOPPY)), 0, "the second maze");
}

#[test]
fn mashing_never_passes() {
    for game in GAMES {
        for keys in [&b"F"[..], b"J", b"FJ", b"FJ ", b"FFJJ"] {
            let passed = holding(|seed| mashed(opened(game, (seed, 1)), keys).passed);
            assert_eq!(passed, 0, "{game:?} {keys:?}");
        }
    }
}

#[test]
fn doing_nothing_ends_every_game() {
    for game in GAMES {
        let ended = holding(|seed| !mashed(opened(game, (seed, 1)), b"").passed);
        assert_eq!(ended, SEEDS.len(), "{game:?}");
    }
}

fn score_in_two_minutes(cabinet: Cabinet, seed: u64, hands: Hands) -> u32 {
    let (mut ms, mut score) = (0, 0);
    play(&mut opened(cabinet, (seed, 8)), hands, |arcade| {
        (ms, score) = (ms + hands.frame, arcade.run.record.score);
        ms >= 120_000
    });
    score
}

#[test]
fn the_score_ranks_skill_once_a_game_is_quick() {
    for game in GAMES {
        let beats = |high: Hands, low: Hands| {
            let score = |seed, hands| score_in_two_minutes(game, seed, hands);
            holding(|seed| score(seed, high) > score(seed, low))
        };
        assert_eq!(beats(SHARP, SLOW), SEEDS.len(), "{game:?}");
        assert!(beats(SLOW, SLOPPY) >= 4, "{game:?}");
    }
}

#[test]
fn the_games_play_the_same_on_a_slow_screen_and_a_fast_one() {
    for game in GAMES {
        for frame in [7, 16, 50] {
            let passed = holding(|seed| passes(game, (seed, 2), Hands { frame, ..SHARP }));
            assert!(passed >= 4, "{game:?} at {frame} ms: {passed} of 5");
        }
    }
}

fn right(game: &Game) -> u32 {
    arcade(game).map_or(0, |arcade| arcade.run.record.tally.right)
}

#[test]
fn a_wrong_key_never_blocks_the_right_one() {
    for cabinet in GAMES {
        for level in [1, 4, 8, 15] {
            let mut game = opened(cabinet, (7, level));
            while game.wanted().is_none() {
                game.tick(20);
            }
            game.press(game_core::Key::Letter(b'0'));
            let (before, key) = (right(&game), game.wanted().unwrap_or_default());
            game.press(game_core::Key::Letter(key));
            assert_eq!(right(&game), before + 1, "{cabinet:?} level {level}");
        }
    }
}

#[test]
fn a_run_goes_on_into_harder_levels_and_marks_only_those_it_beat() {
    for cabinet in GAMES {
        let mut game = opened(cabinet, (1, 3));
        let mut ms = 0;
        play(&mut game, SHARP, |arcade| {
            ms += SHARP.frame;
            arcade.run.stage >= 2 || ms > TEN_MINUTES
        });
        let won = [2, 3].map(|level| game.past().stars_of(cabinet, level));
        assert!(won.iter().all(|stars| *stars > 0), "{cabinet:?}: {won:?}");
        assert!(!game.past().beaten(0) && !game.past().beaten(1), "{cabinet:?} gave levels away");
        assert!(matches!(game.scene(), Scene::Arcade(_)), "{cabinet:?} ended early");
    }
}
