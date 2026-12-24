use crate::pupil::{Flaw, Pupil, at_line, practised, sat_down, troubles};
use crate::{LEVEL, MISSES_E, SWAPS_DK};
use game_core::{Board, Cabinet, Game, Key, Past, Practice, Scene};

fn past_with(flaw: Flaw) -> Past {
    let mut game = sat_down(Cabinet::Fight, (9, LEVEL), Past::default());
    practised(&mut game, &mut Pupil::new(flaw), 700);
    game.past().clone()
}

fn coached(past: Past, cabinet: Cabinet) -> Game {
    coached_by(3, past, cabinet)
}

fn coached_by(seed: u64, past: Past, cabinet: Cabinet) -> Game {
    let mut game = at_line(3, seed, past);
    while matches!(game.scene(), Scene::Coach(held) if held.cabinet != cabinet) {
        game.press(Key::Letter(b'J'));
    }
    game
}

#[doc = "How many of the letters asked for in a hundred are among these."]
fn share(game: &mut Game, keys: &[u8]) -> usize {
    let mut pupil = Pupil::new(Flaw::None);
    let (mut asked, mut ours, mut ever) = (0, 0, game.past().habits.ever());
    while matches!(game.scene(), Scene::Fight(_) | Scene::Arcade(_)) && asked < 400 {
        let key = game.wanted();
        pupil.step(game);
        if game.past().habits.ever() > ever {
            ever = game.past().habits.ever();
            asked += 1;
            ours += usize::from(key.is_some_and(|key| keys.contains(&key)));
        }
    }
    ours * 100 / asked.max(1)
}

#[test]
fn a_practice_game_asks_for_the_hard_key_far_more_often() {
    let past = past_with(MISSES_E);
    for cabinet in Cabinet::ALL {
        let mut usual = sat_down(cabinet, (3, LEVEL), Past::default());
        usual.press(Key::Tab);
        let mut made = coached(past.clone(), cabinet);
        made.press(Key::Tab);
        assert_eq!(made.practice().map(|held| held.level), Some(5), "{cabinet:?}");
        let [usual, made] = [&mut usual, &mut made].map(|game| share(game, b"E"));
        assert!(
            made >= usual * 2 && made >= 20,
            "{cabinet:?}: {made} against {usual} in a hundred"
        );
    }
}

fn finish(game: &mut Game, pupil: &mut Pupil) {
    while !matches!(game.scene(), Scene::Report(_)) {
        pupil.step(game);
    }
    for _ in 0..50 {
        game.tick(20);
    }
}

fn practice(game: &Game) -> Option<(&Practice, Option<u32>)> {
    let Scene::Report(report) = game.scene() else { return None };
    report.practice.as_ref().map(|held| (held, report.now))
}

#[test]
fn a_practice_goes_from_the_exercise_to_the_game_and_back_and_wins_no_stars() {
    let past = past_with(SWAPS_DK);
    let mut game = coached(past.clone(), Cabinet::Fight);
    game.press(Key::Space);
    assert!(matches!(game.scene(), Scene::Drill(_)));
    finish(&mut game, &mut Pupil::new(Flaw::None));
    let (held, now) = practice(&game).unwrap_or_else(|| unreachable!("no practice"));
    assert!(held.before < 80 && now == Some(100), "{} {now:?}", held.before);
    game.press(Key::Space);
    assert!(matches!(game.scene(), Scene::Fight(_)), "{:?}", game.scene());
    finish(&mut game, &mut Pupil::new(Flaw::None));
    assert!(matches!(game.scene(), Scene::Report(held) if held.passed && held.level <= 3));
    game.press(Key::Space);
    assert!(matches!(game.scene(), Scene::Coach(_)) && game.practice().is_none());
    assert_eq!(game.past().stars, past.stars);
    assert_eq!(troubles(&game), [], "the practice did not clear the habit");
}

fn lines(game: &mut Game, pupil: &mut Pupil) -> Vec<Vec<u8>> {
    let mut held: Vec<Vec<u8>> = Vec::new();
    while let Scene::Drill(drill) = game.scene() {
        if drill.at == 0 && held.last() != Some(&drill.line) {
            held.push(drill.line.clone());
        }
        pupil.step(game);
    }
    held
}

#[test]
fn the_exercise_grows_for_clean_lines_and_goes_on_for_messy_ones() {
    let past = past_with(SWAPS_DK);
    let open = || {
        let mut game = coached(past.clone(), Cabinet::Fight);
        game.press(Key::Space);
        game
    };
    let clean = lines(&mut open(), &mut Pupil::new(Flaw::None));
    let messy = lines(&mut open(), &mut Pupil::new(SWAPS_DK));
    assert_eq!(clean.iter().map(Vec::len).collect::<Vec<_>>(), [15, 19, 23]);
    assert!(messy.len() > clean.len() && messy.iter().all(|line| line.len() < 23), "{messy:?}");
    for group in clean.iter().flat_map(|line| line.split(|key| *key == b' ')) {
        assert!(group.contains(&b'D') || group.contains(&b'K'), "{clean:?}");
    }
}

fn turns(game: &Game) -> Option<Vec<Vec<u8>>> {
    let Scene::Arcade(arcade) = game.scene() else { return None };
    let Board::Maze(maze) = &arcade.board else { return None };
    Some(maze.turns.to_vec())
}

#[test]
fn two_keys_are_enough_for_four_turns() {
    let past = past_with(Flaw::Swap(b'F', b'J'));
    for seed in [1, 22, 333, 4444, 55555] {
        let mut game = coached_by(seed, past.clone(), Cabinet::Maze);
        game.press(Key::Tab);
        assert!(turns(&game).is_some_and(|held| held.concat().len() == 12), "{:?}", game.scene());
        let mut pupil = Pupil::new(Flaw::None);
        while let Some(mut held) = turns(&game) {
            held.sort();
            held.dedup();
            assert_eq!(held.len(), 4, "seed {seed}: two turns share {held:?}");
            pupil.step(&mut game);
        }
    }
}

#[doc = "The letters a practice of a player who has only met F and J asks for."]
fn asked(past: &Past, cabinet: Cabinet, start: Key) -> Vec<u8> {
    let (mut game, mut pupil) = (coached(past.clone(), cabinet), Pupil::new(Flaw::None));
    game.press(start);
    let mut held = Vec::new();
    while !matches!(game.scene(), Scene::Report(_)) {
        held.extend(game.wanted().filter(|key| *key != b' '));
        pupil.step(&mut game);
    }
    held.sort_unstable();
    held.dedup();
    held
}

#[test]
fn a_practice_asks_for_no_key_that_was_not_taught() {
    let mut game = sat_down(Cabinet::Fight, (9, 1), Past::default());
    practised(&mut game, &mut Pupil::new(Flaw::Swap(b'F', b'J')), 300);
    for cabinet in Cabinet::ALL {
        for start in [Key::Space, Key::Tab] {
            assert_eq!(asked(game.past(), cabinet, start), b"FJ", "{cabinet:?} {start:?}");
        }
    }
}
