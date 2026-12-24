#![forbid(unsafe_code)]
#![doc = "The ways into a level: space with its lesson, tab without, and a new start."]

mod learner;

use game_core::{Cabinet, Game, Key, Mode, Past, Scene};
use learner::{novice, played, report, returning};

#[test]
fn a_run_goes_on_through_learned_levels_and_stops_for_a_lesson_at_new_keys() {
    for cabinet in Cabinet::ALL {
        let past = Past { learned: vec![1, 1], ..Past::default() };
        let mut game = Game::returning(5, past);
        for key in [Key::Move(1), Key::Move(1), Key::Space] {
            game.press(key);
        }
        while game.cabinet() != cabinet {
            game.press(Key::Letter(b'J'));
        }
        game.press(Key::Tab);
        let held = report(&mut game, None);
        assert!(held.passed && held.guided && held.level == 2, "{cabinet:?}: {held:?}");
        assert!(game.past().beaten(0) && game.past().beaten(1), "{cabinet:?}");
        assert!(matches!(game.scene(), Scene::Intro(intro) if intro.lesson == 2), "{cabinet:?}");
        assert_eq!(game.cabinet(), cabinet);
    }
}

#[test]
fn space_teaches_and_tab_plays_whether_the_keys_are_learned_or_not() {
    for mut game in [novice(5, 3), Game::new(5, 3)] {
        let mut other = game.clone();
        game.press(Key::Space);
        assert!(matches!(game.scene(), Scene::Intro(intro) if intro.lesson == 2));
        other.press(Key::Tab);
        assert_eq!(played(&other), Some((Cabinet::Fight, Mode::Real)));
    }
}

#[test]
fn a_new_start_asks_first_and_forgets_everything() {
    let mut game = returning(3, Cabinet::Maze);
    for key in [Key::Move(1), Key::Space, Key::Space] {
        game.press(key);
    }
    assert!(matches!(game.scene(), Scene::Title(_)) && game.past().knows(2), "no was not picked");
    for key in [Key::Space, Key::Letter(b'J')] {
        game.press(key);
    }
    assert!(game.renews(Key::Space) && !game.renews(Key::Tab));
    game.press(Key::Space);
    assert_eq!(game.past(), &Past::default());
    assert!(matches!(game.scene(), Scene::Intro(intro) if intro.lesson == 0));
}
