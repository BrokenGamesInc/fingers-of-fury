#![forbid(unsafe_code)]
#![doc = "The way from lesson to lesson: no new key without its lesson, in every game."]

mod learner;

use game_core::{Cabinet, Game, Key, Mode, Past, Quiz, Report, Scene, new_keys};
use learner::{novice, pass, played, report, returning, step, type_until};

#[test]
fn continue_teaches_tests_practises_and_plays_in_the_picked_game_then_teaches_again() {
    for cabinet in Cabinet::ALL {
        let mut game = returning(1, cabinet);
        game.press(Key::Space);
        assert!(matches!(game.scene(), Scene::Intro(intro) if intro.lesson == 1), "{cabinet:?}");
        assert!(report(&mut game, None).passed && game.past().knows(1), "{cabinet:?}");
        assert_eq!(played(&game), Some((cabinet, Mode::Spar)));
        assert!(report(&mut game, None).passed, "{cabinet:?}");
        assert!(!game.past().beaten(1), "practice won a star in {cabinet:?}");
        assert_eq!(played(&game), Some((cabinet, Mode::Real)));
        let mut passed = false;
        while !passed {
            passed = report(&mut game, None).passed;
        }
        assert!(game.past().beaten(1), "{cabinet:?}");
        assert!(matches!(game.scene(), Scene::Intro(intro) if intro.lesson == 2), "{cabinet:?}");
    }
}

#[test]
fn no_life_is_lost_in_a_practice_round_of_any_game() {
    for cabinet in Cabinet::ALL {
        let mut game = returning(1, cabinet);
        game.press(Key::Space);
        report(&mut game, None);
        for _ in 0..3000 {
            game.press(Key::Letter(b'0'));
            game.tick(50);
        }
        let lives = game.record().map(|record| record.lives);
        assert!(lives.is_none_or(|lives| lives >= 3), "{cabinet:?}: {lives:?}");
        assert!(!matches!(game.scene(), Scene::Report(held) if held.passed), "{cabinet:?}");
    }
}

fn tested(lesson: usize, seed: u64, missed: u8) -> bool {
    let mut game = novice(seed, lesson + 1);
    for key in [Key::Space, Key::Letter(b'F'), Key::Letter(b'J')] {
        game.press(key);
    }
    type_until(&mut game, None, |scene| matches!(scene, Scene::Quiz(_)));
    report(&mut game, Some(missed)).passed || game.past().knows(lesson)
}

#[test]
fn a_test_is_never_passed_without_both_new_keys() {
    for (lesson, seed) in (0..5).flat_map(|lesson| (0..60).map(move |seed| (lesson, seed))) {
        let passed = new_keys(lesson).iter().any(|key| tested(lesson, seed, *key));
        assert!(!passed, "seed {seed} lesson {lesson}");
    }
}

#[doc = "Takes the test of the third lesson, missing some keys once each time they are asked."]
fn failing(missed: &[u8]) -> Report {
    let game = failed(missed);
    let Scene::Report(held) = game.scene() else { unreachable!("no report") };
    Report::clone(held)
}

fn failed(missed: &[u8]) -> Game {
    let mut game = Game::new(9, 3);
    game.press(Key::Space);
    type_until(&mut game, None, |scene| matches!(scene, Scene::Quiz(_)));
    while let Scene::Quiz(quiz) = game.scene() {
        let slips = quiz.slips == 0 && missed.contains(&quiz.wanted);
        let key = if slips { b'0' } else { quiz.wanted };
        game.press(Key::Letter(key));
    }
    game
}

#[test]
fn a_failed_test_teaches_the_keys_that_failed_it_and_asks_again() {
    for missed in [&b"S"[..], b"SL", b"FJDK"] {
        let mut game = failed(missed);
        let Scene::Report(held) = game.scene() else { unreachable!("no report") };
        let (named, right) = (held.missed.clone(), held.first_try);
        assert!(right.is_some_and(|right| right < Quiz::prompts()), "{right:?}");
        pass(&mut game, 50);
        game.press(Key::Space);
        let mut taught = Vec::new();
        while let Scene::Intro(intro) = game.scene() {
            taught.extend(intro.key());
            step(&mut game, None);
        }
        taught.dedup();
        assert_eq!(taught, named);
        assert!(matches!(game.scene(), Scene::Quiz(quiz) if quiz.lesson == 2));
    }
}

#[test]
fn a_test_is_passed_with_twelve_of_fourteen_right_first_time() {
    assert_eq!((Quiz::needed(), Quiz::prompts()), (12, 14));
}

#[test]
fn a_failed_test_names_the_keys_that_failed_it() {
    assert_eq!((failing(b"").passed, failing(b"").missed), (true, vec![]));
    for missed in [&b"S"[..], b"L", b"SL"] {
        let held = failing(missed);
        assert_eq!((held.passed, &held.missed[..]), (false, missed));
    }
    let old = failing(b"FJDK");
    assert!(!old.passed && old.missed.len() == 1 && b"FJDK".contains(&old.missed[0]), "{old:?}");
}

#[test]
fn a_test_tells_the_speed_it_was_typed_at() {
    let mut game = Game::new(3, 2);
    game.press(Key::Space);
    let speed = report(&mut game, None).tally.speed();
    assert!((150..=260).contains(&speed), "{speed} keys a minute at 260 ms a key");
}

#[test]
fn a_level_won_in_the_arcade_does_not_skip_the_lessons_before_it() {
    let past = Past { stars: vec![0, 0, 0, 0, 0, 0, 0, 0, 3], ..Past::default() };
    assert!(past.beaten(8) && !past.knows(8));
    assert_eq!(past.suggested(Cabinet::Fight), 0);
}

#[test]
fn a_learned_level_goes_on_with_its_practice_round() {
    let past = Past { learned: vec![1], ..Past::default() };
    let mut game = Game::returning(7, past);
    game.press(Key::Space);
    assert_eq!(played(&game), Some((Cabinet::Fight, Mode::Spar)));
}
