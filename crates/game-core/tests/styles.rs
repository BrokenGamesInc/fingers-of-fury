#![forbid(unsafe_code)]
#![doc = "What a slip in a crowd teaches, and how each boss fights."]

use game_core::{Fight, Foe, Game, Key, Kind, Scene, Side};

fn fight(game: &Game) -> Option<&Fight> {
    let Scene::Fight(fight) = game.scene() else { return None };
    Some(fight)
}

fn until(level: usize, ready: impl Fn(&Fight) -> bool) -> Game {
    let mut game = Game::new(3, level);
    game.press(Key::Tab);
    while fight(&game).is_some_and(|fight| !ready(fight)) {
        game.tick(20);
    }
    game
}

fn blamed(game: &mut Game, key: u8) -> u32 {
    let ever = game.past().habits.ever();
    game.press(Key::Letter(key));
    game.past().habits.ever() - ever
}

#[test]
fn a_slip_is_laid_to_a_key_only_when_it_is_clear_which_one_was_meant() {
    let alone = |fight: &Fight| fight.foes.len() == 1;
    assert_eq!(blamed(&mut until(1, alone), b'0'), 1);
    let crowd = |fight: &Fight| fight.foes.len() > 1;
    let mut game = until(1, crowd);
    assert_eq!(blamed(&mut game, b'0'), 0);
    assert_eq!(fight(&game).map(|fight| fight.record.tally.wrong), Some(1), "it cost nothing");
}

fn boss(fight: &Fight) -> Option<&Foe> {
    fight.foes.iter().find(|foe| foe.kind == Kind::Boss)
}

#[doc = "The sides a boss was struck from and the most keys it showed ahead."]
fn seen(level: usize) -> (Vec<Side>, usize) {
    let mut game = Game::new(3, level);
    game.press(Key::Tab);
    let (mut sides, mut most) = (Vec::new(), 0);
    while let Some(held) = fight(&game).filter(|fight| fight.stage == 0) {
        if let Some(foe) = boss(held) {
            sides.push(foe.side());
            most = most.max(foe.ahead().len());
        }
        if let Some(key) = game.wanted() {
            game.press(Key::Letter(key));
        }
        for _ in 0..13 {
            game.tick(20);
        }
    }
    sides.dedup();
    (sides, most)
}

#[test]
fn each_boss_has_a_style_of_its_own() {
    let [monk, ninja, shadow] = [1, 6, 11].map(seen);
    assert_eq!(monk, (vec![Side::Right], 6));
    assert!(ninja.0.len() > 3 && ninja.1 == 6, "{ninja:?}");
    assert_eq!(shadow, (vec![Side::Right], 3));
}
