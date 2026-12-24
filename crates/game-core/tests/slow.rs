#![forbid(unsafe_code)]
#![doc = "A careful beginner gets through the practice round of every game, and spaces are no letters."]

mod slips;

use game_core::{Cabinet, Game, Habits, Key, Past, Scene};
use slips::slip;

const FRAME_MS: u32 = 20;
const REACTION_MS: u32 = 1200;
const SLIP: u32 = 12;
const LIMIT_MS: u32 = 600_000;

fn practising(cabinet: Cabinet, (level, seed): (usize, u64)) -> Game {
    let seat = u32::try_from(cabinet.number()).unwrap_or(0);
    let (stars, learned) = (vec![1; level - 1], vec![1; level]);
    let mut game = Game::returning(seed, Past { stars, learned, seat, ..Past::default() });
    game.press(Key::Space);
    game
}

fn slowly(game: &mut Game, count: u32) {
    if let Some(key) = game.wanted() {
        let slipped = count.is_multiple_of(SLIP);
        game.press(Key::Letter(if slipped { slip(game, key, count) } else { key }));
    }
    for _ in 0..REACTION_MS / FRAME_MS {
        game.tick(FRAME_MS);
    }
}

#[doc = "The milliseconds a practice round took and whether it was passed."]
fn round(cabinet: Cabinet, at: (usize, u64)) -> (u32, bool) {
    let mut game = practising(cabinet, at);
    for count in 1..=LIMIT_MS / REACTION_MS {
        if let Scene::Report(report) = game.scene() {
            return (count * REACTION_MS, report.passed);
        }
        slowly(&mut game, count);
    }
    (LIMIT_MS, false)
}

#[test]
fn a_careful_beginner_ends_and_passes_the_practice_of_every_game() {
    let levels = || [1, 5, 10, 15].into_iter().flat_map(|level| [7, 22, 333].map(|at| (level, at)));
    for cabinet in Cabinet::ALL {
        let rounds: Vec<_> = levels().map(|at| (at, round(cabinet, at))).collect();
        let slow = rounds.iter().filter(|(_, (ms, passed))| !passed || *ms > LIMIT_MS / 3);
        assert_eq!(slow.count(), 0, "{cabinet:?} {rounds:?}");
        println!(
            "{cabinet:?} {:?}",
            rounds.iter().map(|(_, (ms, _))| ms / 1000).collect::<Vec<_>>()
        );
    }
}

#[doc = "Where a row of habits keeps the slips of all presses: after thirty keys, jumps and steps."]
const ALL_SLIPS: usize = 1 + 32 * 5 + 1;

#[doc = "A row of habits with D missed for K half of the time."]
fn mixed_up() -> Vec<u32> {
    let head = std::iter::once(600).chain([20, 0, 0, 0, 20].repeat(2)).chain([12, 12, 0, 0, 24]);
    let rest = [20, 0, 0, 0, 20].repeat(30);
    head.chain(rest).chain([u32::from(b'D'), u32::from(b'K'), 12]).collect()
}

#[test]
fn a_letter_in_place_of_a_space_is_no_slip_of_a_letter() {
    let habits = Habits::of_row(&mixed_up());
    let mut game = Game::returning(3, Past { habits, ..Past::default() });
    for key in [Key::Move(1), Key::Move(1), Key::Move(1), Key::Space, Key::Space] {
        game.press(key);
    }
    assert!(matches!(game.scene(), Scene::Drill(_)), "{:?}", game.scene());
    while matches!(game.scene(), Scene::Drill(_)) {
        slowly_spaced(&mut game);
    }
    let wrong = matches!(game.scene(), Scene::Report(held) if held.tally.wrong > 0);
    assert!(wrong, "the exercise did not count the missed spaces");
    assert_eq!(game.past().habits.row().get(ALL_SLIPS), Some(&0));
}

fn slowly_spaced(game: &mut Game) {
    match game.wanted() {
        Some(b' ') => {
            for key in [Key::Letter(b'A'), Key::Letter(b'A'), Key::Space] {
                game.press(key);
            }
        }
        Some(key) => {
            game.press(Key::Letter(key));
        }
        None => {}
    }
    game.tick(FRAME_MS);
}
