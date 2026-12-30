#![forbid(unsafe_code)]
#![doc = "Simulated players with one bad habit each: the game must name that habit and no other, and make practice that asks for it."]

mod practice;
mod pupil;

use game_core::{Cabinet, Game, Habits, Past, Trouble};
use pupil::{Flaw, Pupil, practised, sat_down, troubles};

const SEEDS: [u64; 3] = [1, 22, 333];
const LEVEL: usize = 8;
#[doc = "The games that show which key they want."]
const CLEAR: [Cabinet; 3] = [Cabinet::Fight, Cabinet::Wall, Cabinet::Raid];
const SWAPS_DK: Flaw = Flaw::Swap(b'D', b'K');
const MISSES_E: Flaw = Flaw::Miss(b'E', *b"SRD");

fn told(cabinet: Cabinet, seed: u64, flaw: Flaw) -> Vec<Trouble> {
    let mut game = sat_down(cabinet, (seed, LEVEL), Past::default());
    practised(&mut game, &mut Pupil::new(flaw), 700);
    troubles(&game)
}

#[doc = "What each game says of one flaw, the seeds at the same time."]
fn all_told(games: &[Cabinet], flaw: Flaw) -> Vec<(Cabinet, u64, Vec<Trouble>)> {
    std::thread::scope(|scope| {
        let sit = |game: Cabinet| {
            SEEDS
                .map(|seed| (seed, scope.spawn(move || told(game, seed, flaw))))
                .map(|held| (game, held))
        };
        let sittings = games.iter().flat_map(|game| sit(*game));
        let finished = |run: std::thread::ScopedJoinHandle<'_, _>| {
            run.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        };
        sittings.map(|(game, (seed, run))| (game, seed, finished(run))).collect()
    })
}

fn assert_told(games: &[Cabinet], flaw: Flaw, expected: &[Trouble]) {
    let held = all_told(games, flaw);
    assert_eq!(held.len(), games.len() * SEEDS.len(), "a sitting broke down");
    for (cabinet, seed, told) in held {
        assert_eq!(told, expected, "{cabinet:?} seed {seed} {flaw:?}");
    }
}

#[test]
fn two_mixed_up_keys_are_named_as_a_pair() {
    assert_told(&CLEAR, SWAPS_DK, &[Trouble::Swap(b'D', b'K')]);
}

#[test]
fn a_key_that_is_missed_is_named() {
    assert_told(&CLEAR, MISSES_E, &[Trouble::Miss(b'E')]);
}

#[test]
fn the_maze_where_the_goal_is_a_guess_never_blames_another_key() {
    for (flaw, keys) in [(SWAPS_DK, *b"DK"), (MISSES_E, *b"EE")] {
        for (_, seed, told) in all_told(&[Cabinet::Maze], flaw) {
            let [one, other] = keys;
            let ours = [Trouble::Swap(one, other), Trouble::Miss(one), Trouble::Miss(other)];
            assert!(told.iter().all(|held| ours.contains(held)), "seed {seed}: {told:?}");
        }
    }
}

#[test]
fn a_finger_that_misses_on_its_keys_is_named_once() {
    let flaw = Flaw::Finger(*b"FGR", *b"DTV");
    assert_told(&[Cabinet::Fight, Cabinet::Raid], flaw, &[Trouble::Finger(3)]);
}

#[test]
fn a_slow_key_is_named_where_a_game_can_time_it() {
    assert_told(&[Cabinet::Fight, Cabinet::Raid], Flaw::Slow(b'S'), &[Trouble::Slow(b'S')]);
}

#[test]
fn slips_on_every_key_are_told_as_typing_too_fast() {
    assert_told(&[Cabinet::Fight, Cabinet::Raid], Flaw::Rush, &[Trouble::Rush]);
}

#[test]
fn clean_players_have_no_trouble_however_slow_or_patient() {
    for flaw in [Flaw::None, Flaw::Even] {
        assert_told(&Cabinet::ALL, flaw, &[]);
    }
    assert_told(&[Cabinet::Fight], Flaw::Patient, &[]);
}

#[test]
fn a_habit_that_is_gone_is_soon_forgotten() {
    let mut game = sat_down(Cabinet::Fight, (5, 4), Past::default());
    practised(&mut game, &mut Pupil::new(SWAPS_DK), 400);
    assert_eq!(troubles(&game), [Trouble::Swap(b'D', b'K')]);
    let typed = |game: &Game| b"DK".map(|key| game.past().habits.key(key).ever);
    let before = typed(&game);
    let mut pupil = Pupil::new(Flaw::None);
    while !troubles(&game).is_empty() {
        practised(&mut game, &mut pupil, 1);
    }
    let after = typed(&game);
    let clean = after.iter().sum::<u32>() - before.iter().sum::<u32>();
    assert!(clean <= 100, "{clean} clean presses of two keys before it was forgotten");
}

#[test]
fn nothing_is_said_before_there_are_enough_presses() {
    let mut game = sat_down(Cabinet::Fight, (5, 1), Past::default());
    practised(&mut game, &mut Pupil::new(Flaw::Swap(b'F', b'J')), 50);
    assert_eq!(troubles(&game), []);
}

#[test]
fn habits_come_back_from_a_save_as_they_were() {
    let mut game = sat_down(Cabinet::Raid, (5, LEVEL), Past::default());
    practised(&mut game, &mut Pupil::new(SWAPS_DK), 400);
    let habits = &game.past().habits;
    let kept = Habits::of_row(&habits.row());
    assert_eq!((kept.row(), kept.findings()), (habits.row(), habits.findings()));
    assert_eq!(Habits::of_row(&[]), Habits::default());
    let torn = Habits::of_row(&[u32::MAX; 400]);
    assert!(torn.findings().len() <= 3);
}

#[test]
fn the_next_level_is_the_first_whose_test_or_boss_is_still_to_pass() {
    let with = |stars: Vec<u32>, learned| Past { stars, learned, ..Past::default() };
    let next = |past: Past| past.suggested(Cabinet::Wall);
    assert_eq!(next(with(Vec::new(), Vec::new())), 0);
    assert_eq!(next(with(vec![1, 0, 2], vec![1, 1, 1])), 1);
    assert_eq!(next(with(vec![1, 1, 2], vec![1, 1])), 2);
    let all: Vec<u32> = (0..15).map(|level| if level == 4 { 1 } else { 3 }).collect();
    assert_eq!(with(all, vec![1; 15]).suggested(Cabinet::Fight), 4);
}
