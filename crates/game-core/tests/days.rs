#![forbid(unsafe_code)]
#![doc = "A new day opens with a warm-up over old keys, a run can be held, and scrolls ask for whole sentences."]

mod learner;

use game_core::{Cabinet, Drill, Game, Item, Key, Mode, Past, Report, Scene, Task, lesson_count};
use learner::{novice, pass, played, report, returning, type_until};

fn next_day(levels: usize) -> Game {
    let mut game = returning(levels, Cabinet::Fight).on_day(20_000);
    game.press(Key::Space);
    game
}

const fn reviewing(game: &Game) -> bool {
    matches!(game.scene(), Scene::Quiz(quiz) if quiz.review)
}

#[test]
fn a_new_day_warms_up_old_keys_once_and_then_goes_on_with_the_lessons() {
    let mut game = next_day(3);
    assert!(reviewing(&game));
    let held = report(&mut game, None);
    assert!(held.task == Task::Review && held.missed.is_empty());
    assert_eq!(game.past().warmed, 20_000);
    assert!(matches!(game.scene(), Scene::Intro(intro) if intro.lesson == 3), "{:?}", game.scene());
    let mut again = Game::returning(3, game.past().clone()).on_day(20_000);
    again.press(Key::Space);
    assert!(!reviewing(&again), "a second warm-up on the same day");
    let mut tomorrow = Game::returning(3, game.past().clone()).on_day(20_001);
    tomorrow.press(Key::Space);
    assert!(reviewing(&tomorrow));
}

#[test]
fn a_warm_up_asks_only_for_learned_keys_and_teaches_the_forgotten_ones_again() {
    let mut game = next_day(3);
    let mut asked = Vec::new();
    while let Scene::Quiz(quiz) = game.scene() {
        asked.push(quiz.wanted);
        let key = if quiz.wanted == b'D' { b'0' } else { quiz.wanted };
        game.press(Key::Letter(key));
    }
    asked.sort_unstable();
    asked.dedup();
    assert_eq!(asked, b"DFJKLS");
    pass(&mut game, 50);
    game.press(Key::Space);
    assert_eq!(game.wanted(), Some(b'D'));
    type_until(
        &mut game,
        None,
        |scene| !matches!(scene, Scene::Intro(held) if held.lesson == 3 && held.key() == Some(b'D')),
    );
    assert!(matches!(game.scene(), Scene::Intro(intro) if intro.lesson == 3), "{:?}", game.scene());
    assert_eq!(game.past().learned, [1; 3], "a warm-up passed or lost a lesson");
}

#[test]
fn a_player_with_one_lesson_or_none_has_nothing_to_warm_up() {
    for levels in 0..2 {
        assert!(!reviewing(&next_day(levels)), "{levels}");
    }
}

#[test]
fn a_held_run_of_any_game_stands_still_until_space() {
    for cabinet in Cabinet::ALL {
        let mut game = Game::returning(
            5,
            Past { learned: vec![1; 15], seat: seat(cabinet), ..Past::default() },
        );
        for key in [Key::Move(1), Key::Move(1), Key::Space, Key::Tab] {
            game.press(key);
        }
        pass(&mut game, 100);
        game.press(Key::Escape);
        let before = format!("{:?}", game.scene());
        pass(&mut game, 3000);
        game.press(Key::Letter(b'F'));
        assert!(game.paused() && format!("{:?}", game.scene()) == before, "{cabinet:?}");
        game.press(Key::Space);
        pass(&mut game, 10);
        assert!(!game.paused() && format!("{:?}", game.scene()) != before, "{cabinet:?}");
        assert_eq!(played(&game), Some((cabinet, Mode::Real)));
        for key in [Key::Escape; 2] {
            game.press(key);
        }
        assert!(!game.paused() && matches!(game.scene(), Scene::Menu), "{cabinet:?}");
    }
}

fn seat(cabinet: Cabinet) -> u32 {
    u32::try_from(cabinet.number()).unwrap_or(0)
}

fn scroll(past: Past, seed: u64) -> Game {
    let mut game = Game::returning(seed, past);
    while !matches!(game.scene(), Scene::Title(Item::Scrolls)) {
        game.press(Key::Move(1));
    }
    game.press(Key::Space);
    game
}

fn drill(game: &Game) -> &Drill {
    let Scene::Drill(drill) = game.scene() else { unreachable!("{:?}", game.scene()) };
    drill
}

#[test]
fn a_scroll_is_three_sentences_of_learned_keys_and_ends_back_on_its_line() {
    for (lessons, seed) in
        (5..=lesson_count()).flat_map(|held| (0..20).map(move |seed| (held, seed)))
    {
        let past = Past { learned: vec![1; lessons], ..Past::default() };
        let mut game = scroll(past, seed);
        let mut lines = Vec::new();
        while let Scene::Drill(drill) = game.scene() {
            assert!(drill.known, "{lessons} lessons are enough for a scroll");
            if lines.last() != Some(&drill.line) {
                lines.push(drill.line.clone());
            }
            learner::step(&mut game, None);
        }
        let known = game_core::keys_of(lessons - 1);
        assert!(lines.concat().iter().all(|key| *key == b' ' || known.contains(key)));
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert!(held(&game).task == Task::Scroll && held(&game).passed);
        pass(&mut game, 50);
        game.press(Key::Space);
        assert!(matches!(game.scene(), Scene::Title(Item::Scrolls)));
    }
}

fn held(game: &Game) -> &Report {
    let Scene::Report(report) = game.scene() else { unreachable!("{:?}", game.scene()) };
    report
}

#[test]
fn a_beginner_gets_a_home_row_scroll_marked_as_not_known_and_can_leave_it() {
    let mut game = scroll(Past::default(), 1);
    assert!(!drill(&game).known);
    game.press(Key::Escape);
    assert!(matches!(game.scene(), Scene::Title(Item::Scrolls)));
}

#[test]
fn a_champion_who_skipped_the_lessons_still_has_them_to_learn() {
    let mut game = novice(3, lesson_count());
    game.press(Key::Tab);
    let ending = report(&mut game, None);
    assert!(ending.champion);
    assert_eq!(ending.unlearned, lesson_count());
    let mut game = Game::new(3, lesson_count());
    game.press(Key::Tab);
    let ending = report(&mut game, None);
    assert!(ending.champion && ending.unlearned == 0);
}
