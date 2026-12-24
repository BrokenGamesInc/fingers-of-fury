#![forbid(unsafe_code)]
#![doc = "Every level can be beaten, each key has a finger, and the last boss ends the game."]

mod player;
mod slips;

use game_core::{Game, Key, Kind, Report, WORLD, finger_of, lesson_count, new_keys, text};
use player::{Skill, fight_out, play};

const SHARP: Skill = Skill { reaction: 260, slip: 0, patient: false };

fn from_level(seed: u64, level: usize, skill: Skill) -> Report {
    let mut game = Game::new(seed, level);
    game.press(Key::Tab);
    let report = fight_out(&mut game, skill);
    report.unwrap_or_else(|| unreachable!("level {level} never ended"))
}

const fn typist(reaction: u32, slip: u32) -> Skill {
    Skill { reaction, slip, patient: false }
}

fn assert_world_passable(level: usize, slip: u32) {
    let needed = [900, 750, 600].get((level - 1) / WORLD).copied().unwrap_or(600);
    for seed in [1, 22, 333, 4444, 55555] {
        let report = from_level(seed, level, typist(needed, slip));
        assert!(report.passed, "level {level} seed {seed} slip {slip}: {report:?}");
    }
}

#[test]
fn each_world_is_beaten_by_a_faster_typist_than_the_one_before() {
    for level in 1..=lesson_count() {
        assert_world_passable(level, 12);
        assert_world_passable(level, 0);
    }
}

#[test]
fn the_last_world_stops_a_player_who_types_like_a_beginner() {
    for seed in [1, 22, 333] {
        assert!(!from_level(seed, lesson_count(), typist(900, 12)).passed, "seed {seed}");
    }
}

#[test]
fn a_sharp_player_wins_the_whole_game() {
    for seed in [1, 22, 333, 4444, 55555] {
        let report = from_level(seed, 1, SHARP);
        assert!(report.champion && report.level == lesson_count(), "seed {seed}: {report:?}");
    }
}

#[test]
fn every_key_of_every_level_has_its_own_finger_and_a_wave_plan() {
    let fingers = text("fingers");
    for level in 0..lesson_count() {
        let keys = new_keys(level);
        assert_eq!(keys.len(), 2, "level {level}");
        for key in keys {
            let entry = [*key, b'0' + finger_of(*key)];
            assert!(
                fingers.split(' ').any(|held| held.as_bytes() == entry),
                "{}",
                char::from(*key)
            );
        }
        assert!(text(&format!("waves{}", level + 1)).ends_with('B'), "level {level}");
    }
}

#[test]
fn the_reaching_keys_go_to_the_right_fingers() {
    let held: Vec<u8> = b"RTFGVBYUHJNMIK,OL.P;/".iter().map(|key| finger_of(*key)).collect();
    assert_eq!(held, [3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 5, 5, 5, 6, 6, 6, 7, 7, 7]);
}

fn boss_keys(seed: u64, level: usize) -> Vec<u8> {
    let mut game = Game::new(seed, level);
    game.press(Key::Tab);
    let mut asked = Vec::new();
    play(&mut game, SHARP, |fight| {
        let bosses = fight.foes.iter().filter(|foe| foe.kind == Kind::Boss);
        asked.extend(bosses.filter(|_| fight.keys_lesson() + 1 == level).flat_map(|foe| &foe.word));
    });
    asked
}

#[test]
fn every_boss_asks_for_both_new_keys_and_spells_nothing_rude() {
    for level in 1..=lesson_count() {
        let asked: Vec<u8> = [1, 22, 333].iter().flat_map(|seed| boss_keys(*seed, level)).collect();
        for key in new_keys(level - 1) {
            assert!(asked.contains(key), "level {level} never asks {}", char::from(*key));
        }
        let text = String::from_utf8_lossy(&asked);
        assert!(!text.contains("ASS") && !text.contains("FUK"), "level {level}");
    }
}

const RUDE: [&str; 6] = ["BOOB", "SHAG", "TARD", "ARSE", "POO", "TURD"];

#[test]
fn no_attacker_spells_a_rude_word_where_two_words_meet() {
    for seed in 0..40 {
        let mut game = Game::new(seed * 7919 + 3, lesson_count());
        game.press(Key::Tab);
        play(&mut game, SHARP, |fight| {
            for foe in &fight.foes {
                let word = String::from_utf8_lossy(&foe.word);
                assert!(!RUDE.iter().any(|rude| word.contains(rude)), "{word}");
            }
        });
    }
}

#[test]
fn a_fast_player_is_pushed_hard_but_can_still_win() {
    let lost: u32 = [1, 22, 333, 4444, 55555].iter().map(|seed| lives_lost(*seed)).sum();
    assert!(lost >= 3, "only {lost} lives lost in five whole games");
}

fn lives_lost(seed: u64) -> u32 {
    let mut game = Game::new(seed, 1);
    game.press(Key::Tab);
    let (mut lives, mut lost) = (3_u32, 0);
    play(&mut game, SHARP, |fight| {
        lost += lives.saturating_sub(fight.record.lives);
        lives = fight.record.lives;
    });
    lost
}

#[test]
fn the_arrows_reach_every_level_and_stop_at_the_ends() {
    let mut game = Game::new(1, 8);
    let mut picked = |by| {
        game.press(Key::Move(by));
        game.lesson()
    };
    assert_eq!([7, -5, -9, 5, 5, 5].map(&mut picked), [14, 9, 0, 5, 10, 14]);
}
