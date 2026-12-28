#![forbid(unsafe_code)]
#![doc = "A scroll asks for whole sentences of learned keys, and for the newest ones while lessons remain."]

use game_core::{Drill, Game, Item, Key, Past, Report, Scene, Task, lesson_count};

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
            type_line(&mut game, 0);
        }
        let known = game_core::keys_of(lessons - 1);
        assert!(lines.concat().iter().all(|key| *key == b' ' || known.contains(key)));
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert!(held(&game).task == Task::Scroll && held(&game).passed);
        for _ in 0..50 {
            game.tick(20);
        }
        game.press(Key::Space);
        assert!(matches!(game.scene(), Scene::Title(Item::Scrolls)));
    }
}

fn typed(lessons: usize, seed: u64) -> Vec<u8> {
    let mut game = scroll(Past { learned: vec![1; lessons], ..Past::default() }, seed);
    let mut typed = Vec::new();
    while matches!(game.scene(), Scene::Drill(_)) {
        typed.extend_from_slice(&drill(&game).line);
        type_line(&mut game, 0);
    }
    typed
}

#[test]
fn a_scroll_asks_for_each_newest_key_while_lessons_remain() {
    for (lessons, seed) in
        (5..lesson_count()).flat_map(|held| (0..50).map(move |seed| (held, seed)))
    {
        let (typed, known) = (typed(lessons, seed), game_core::keys_of(lessons - 1));
        for key in game_core::new_keys(lessons - 1) {
            let fits = |line: &str| line.bytes().all(|at| at == b' ' || known.contains(&at));
            let mut scrolls = game_core::text("scrolls").split('|');
            let held = scrolls.any(|line| fits(line) && line.as_bytes().contains(key));
            assert!(!held || typed.contains(key), "lesson {lessons}, seed {seed}");
        }
    }
}

#[test]
fn a_scroll_after_every_lesson_does_not_always_ask_for_the_last_keys() {
    assert!((0..50).any(|seed| !typed(lesson_count(), seed).contains(&b'Z')));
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

fn type_line(game: &mut Game, slips: usize) {
    let slipped = std::iter::repeat_n(Key::Letter(b'0'), slips);
    let line = drill(game).line.clone();
    let line = line.into_iter().map(|key| if key == b' ' { Key::Space } else { Key::Letter(key) });
    for key in slipped.chain(line) {
        game.press(key);
    }
}

#[test]
fn a_scroll_with_many_slips_on_any_line_still_ends_in_its_report() {
    for slips in [[4, 0, 0], [0, 4, 0], [0, 0, 4]] {
        let mut game = scroll(Past { learned: vec![1; 8], ..Past::default() }, 5);
        for count in slips {
            type_line(&mut game, count);
        }
        assert!(held(&game).task == Task::Scroll, "{slips:?}");
    }
}
