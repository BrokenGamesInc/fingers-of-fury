#![forbid(unsafe_code)]
#![doc = "Simulated players: the score must rank skill, and every fight must end."]

mod player;

use game_core::{Game, Key, Report, Scene};
use player::{Skill, answer, fight_out, intro, play, prompt};

const SEEDS: [u64; 5] = [1, 22, 333, 4444, 55555];
const SHARP: Skill = Skill { reaction: 260, slip: 0 };
const SLOW: Skill = Skill { reaction: 900, slip: 0 };
const SLOPPY: Skill = Skill { reaction: 260, slip: 3 };

fn real(seed: u64, skill: Skill) -> Report {
    let mut game = Game::new(seed, 1);
    game.press(Key::Tab);
    let report = fight_out(&mut game, skill);
    assert!(report.is_some(), "the fight never ended");
    report.unwrap_or_else(|| unreachable!())
}

#[test]
fn fast_and_clean_beats_slow_and_clean_beats_sloppy() {
    for seed in SEEDS {
        let [sharp, slow, sloppy] = [SHARP, SLOW, SLOPPY].map(|skill| real(seed, skill));
        assert!(sharp.score > slow.score, "seed {seed}: {} {}", sharp.score, slow.score);
        assert!(slow.score > sloppy.score, "seed {seed}: {} {}", slow.score, sloppy.score);
        assert!(sharp.passed && !sloppy.passed, "seed {seed}");
    }
}

fn mashed(seed: u64, keys: &[u8]) -> Report {
    let mut game = Game::new(seed, 1);
    game.press(Key::Tab);
    let mut presses = keys.iter().cycle();
    for turn in 0..90_000_u32 {
        if let Scene::Report(report) = game.scene() {
            return report.clone();
        }
        if let Some(key) = turn.is_multiple_of(5).then(|| presses.next()).flatten() {
            game.press(Key::Letter(*key));
        }
        game.tick(20);
    }
    unreachable!("mashing never ended")
}

#[test]
fn mashing_one_key_or_both_never_unlocks() {
    for seed in SEEDS {
        for keys in [&b"F"[..], b"FJ"] {
            let report = mashed(seed, keys);
            assert!(!report.passed, "seed {seed} {keys:?}");
            assert!(report.score < real(seed, SLOW).score / 2, "seed {seed}: {}", report.score);
        }
    }
}

#[test]
fn an_idle_player_is_beaten() {
    let mut game = Game::new(3, 1);
    game.press(Key::Tab);
    for _ in 0..3000 {
        game.tick(50);
    }
    assert!(matches!(game.scene(), Scene::Report(report) if report.score == 0));
}

#[test]
fn the_fight_heats_up_for_a_sharp_player_and_opens_the_next_lesson() {
    let report = real(9, SHARP);
    assert!(report.knockouts > 40 && report.rank() == b'S', "{report:?}");
    let mut game = Game::new(9, 1);
    game.press(Key::Tab);
    fight_out(&mut game, SHARP);
    assert_eq!(game.unlocked(), 2);
}

#[test]
fn practice_ends_for_a_player_who_never_presses() {
    let mut game = Game::new(4, 1);
    game.press(Key::Space);
    intro(&mut game);
    assert!(prompt(&game).is_some());
    answer(&mut game);
    game.press(Key::Space);
    for _ in 0..6000 {
        game.tick(50);
    }
    assert!(matches!(game.scene(), Scene::Report(report) if !report.passed && report.score == 0));
}

fn spar(seed: u64, skill: Skill) -> Report {
    let mut game = Game::new(seed, 1);
    game.press(Key::Space);
    intro(&mut game);
    answer(&mut game);
    game.press(Key::Space);
    let report = fight_out(&mut game, skill);
    report.unwrap_or_else(|| unreachable!("sparring never ended"))
}

#[test]
fn practice_ranks_a_fast_player_above_a_slow_one() {
    for seed in SEEDS {
        let [sharp, slow] = [SHARP, SLOW].map(|skill| spar(seed, skill));
        assert_eq!(sharp.rank(), b'S', "seed {seed}: {sharp:?}");
        assert!(slow.rank() != b'S' && sharp.tally.speed() > slow.tally.speed() * 2);
    }
}

fn empty_frames(game: &mut Game, skill: Skill) -> (u32, u32) {
    let (mut empty, mut all) = (0, 0);
    play(game, skill, |fight| {
        empty += u32::from(fight.foes.is_empty());
        all += 1;
    });
    (empty, all)
}

#[test]
fn a_fast_player_is_not_left_waiting() {
    for seed in SEEDS {
        let mut game = Game::new(seed, 1);
        game.press(Key::Tab);
        let (empty, all) = empty_frames(&mut game, SHARP);
        assert!(empty * 5 < all, "seed {seed}: {empty} of {all}");
    }
}

fn idle_losses() -> Vec<u32> {
    let mut game = Game::new(3, 1);
    game.press(Key::Tab);
    let (mut lost, mut lives) = (Vec::new(), 3);
    for frame in 0..3000 {
        game.tick(50);
        let Scene::Fight(fight) = game.scene() else { break };
        if fight.record.lives < lives {
            lives = fight.record.lives;
            lost.push(frame * 50);
        }
    }
    lost
}

#[test]
fn one_freeze_does_not_cost_two_lives_at_once() {
    let lost = idle_losses();
    assert!(lost.len() == 2 && lost.windows(2).all(|pair| pair[1] - pair[0] >= 1500), "{lost:?}");
}

#[test]
fn a_careful_beginner_passes() {
    let beginner = Skill { reaction: 1200, slip: 12 };
    for seed in SEEDS {
        assert!(spar(seed, beginner).passed && real(seed, beginner).passed, "seed {seed}");
    }
}
