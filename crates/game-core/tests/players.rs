#![forbid(unsafe_code)]
#![doc = "Simulated players: the score must rank skill, and every fight must end."]

mod masher;
mod player;
mod slips;
mod training;

use game_core::{Cabinet, Game, Key, Report, Scene, lesson_count};
use masher::mashed;
use player::{Skill, fight_out, play};
use training::{answer, intro, prompt};

const SEEDS: [u64; 5] = [1, 22, 333, 4444, 55555];
const SHARP: Skill = Skill { reaction: 260, slip: 0, patient: false };
const SLOW: Skill = Skill { reaction: 900, slip: 0, patient: false };
const SLOPPY: Skill = Skill { reaction: 260, slip: 3, patient: false };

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

#[test]
fn mashing_one_key_or_both_never_unlocks() {
    for seed in SEEDS {
        for keys in [&b"F"[..], b"FJ", b"FJ "] {
            let mut game = Game::new(seed, 1);
            game.press(Key::Tab);
            let report = mashed(game, keys);
            assert!(!report.passed, "seed {seed} {keys:?}");
            assert!(report.score < real(seed, SLOW).score / 2, "seed {seed}: {}", report.score);
        }
    }
}

#[test]
fn the_fight_heats_up_for_a_sharp_player_and_fills_every_star() {
    let report = real(9, SHARP);
    assert!(report.knockouts > 40 && report.rank() == b'S', "{report:?}");
    let mut game = Game::new(9, 1);
    game.press(Key::Tab);
    fight_out(&mut game, SHARP);
    assert!((0..lesson_count()).all(|level| game.past().stars_of(Cabinet::Fight, level) == 3));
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
        assert!(
            slow.rank() != b'S' && sharp.tally.speed() > slow.tally.speed() * 2,
            "{sharp:?} {slow:?}"
        );
    }
}

fn empty_frames(game: &mut Game, skill: Skill) -> (u32, u32) {
    let (mut empty, mut all) = (0, 0);
    play(game, skill, |fight| {
        empty += u32::from(fight.card.is_none() && fight.foes.is_empty());
        all += u32::from(fight.card.is_none());
    });
    (empty, all)
}

#[test]
fn a_fast_player_is_not_left_waiting() {
    for seed in SEEDS {
        let mut game = Game::new(seed, 1);
        game.press(Key::Tab);
        let (empty, all) = empty_frames(&mut game, SHARP);
        assert!(empty * 4 < all, "seed {seed}: {empty} of {all}");
    }
}

#[test]
fn a_careful_beginner_passes() {
    let beginner = Skill { reaction: 1200, slip: 12, patient: false };
    for seed in SEEDS {
        assert!(spar(seed, beginner).passed && real(seed, beginner).passed, "seed {seed}");
    }
}

#[doc = "The levels reached in one run for every seed, added up."]
fn reached(skill: Skill) -> usize {
    SEEDS.iter().map(|seed| real(*seed, skill).level).sum()
}

#[test]
fn slips_never_take_a_run_further_than_clean_typing() {
    for reaction in [1000, 700, 500] {
        let [clean, rare, often] =
            [0, 20, 12].map(|slip| reached(Skill { reaction, slip, ..SLOW }));
        assert!(clean >= rare && clean >= often, "{reaction} ms: {clean} {rare} {often}");
    }
}

fn first_stage_score(seed: u64, skill: Skill) -> u32 {
    let mut game = Game::new(seed, 1);
    game.press(Key::Tab);
    let mut score = 0;
    play(&mut game, skill, |fight| {
        if fight.stage == 0 {
            score = fight.record.score;
        }
    });
    score
}

#[test]
fn waiting_for_the_close_hit_pays_over_a_stage() {
    let patient = Skill { patient: true, ..SHARP };
    for seed in SEEDS {
        let [early, late] = [SHARP, patient].map(|skill| first_stage_score(seed, skill));
        assert!(late * 4 > early * 5, "seed {seed}: {early} {late}");
    }
}

fn front_foe_takes_its_key(game: &mut Game) {
    let Scene::Fight(fight) = game.scene() else { return };
    let Some(front) = fight.nearest() else { return };
    let (number, done, Some(key)) = (front.number, front.done, front.wants()) else { return };
    game.press(Key::Letter(key));
    let Scene::Fight(after) = game.scene() else { return };
    let kept = after.foes.iter().find(|foe| foe.number == number);
    assert!(kept.is_none_or(|foe| foe.done == done + 1), "another foe took the key");
}

#[test]
fn the_gold_framed_foe_always_takes_its_own_key() {
    let mut game = Game::new(8, 1);
    game.press(Key::Tab);
    for frame in 0..20_000 {
        game.tick(20);
        if frame % 20 == 0 {
            front_foe_takes_its_key(&mut game);
        }
    }
}

#[test]
fn the_report_of_a_test_names_its_level() {
    let mut game = Game::new(4, 2);
    game.press(Key::Space);
    intro(&mut game);
    answer(&mut game);
    assert!(matches!(game.scene(), Scene::Report(report) if report.level == 2 && report.passed));
}
