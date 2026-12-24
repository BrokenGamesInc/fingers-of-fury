#![forbid(unsafe_code)]
#![doc = "Two attackers of Finger Fight give more for clean keys, and nothing after a slip."]

use game_core::{Fight, Foe, Game, Key, Kind, Scene, Technique};

fn tap(game: &mut Game, key: u8) {
    game.press(Key::Letter(key));
}

fn fight(game: &Game) -> Option<&Fight> {
    if let Scene::Fight(fight) = game.scene() { Some(fight) } else { None }
}

#[doc = "Plays on until an attacker of one kind is the nearest, untouched, with company."]
fn facing(kind: Kind) -> Game {
    let mut game = Game::new(4, 6);
    game.press(Key::Tab);
    for _ in 0..90_000 {
        let next = fight(&game).and_then(|held| held.nearest().filter(|_| held.foes.len() > 1));
        if next.is_some_and(|foe| foe.kind == kind && foe.done == 0 && foe.closeness() > 300) {
            return game;
        }
        let ripe = fight(&game).and_then(Fight::nearest).filter(|foe| foe.closeness() > 350);
        if let Some(key) = ripe.and_then(Foe::wants) {
            tap(&mut game, key);
        }
        game.tick(20);
    }
    unreachable!("no {kind:?} came")
}

fn finish(game: &mut Game, slip: bool) -> Option<Technique> {
    let word = fight(game).and_then(Fight::nearest).map_or_else(Vec::new, |foe| foe.word.clone());
    for (at, key) in word.iter().enumerate() {
        if slip && at == 1 {
            tap(game, b'0');
        }
        tap(game, *key);
    }
    let blow = fight(game).and_then(|held| held.blows.last());
    assert!(blow.is_some_and(|blow| blow.down), "it never fell");
    blow.and_then(|blow| blow.technique)
}

fn farthest(game: &Game) -> u32 {
    let foes = fight(game).map(|held| held.foes.iter().map(Foe::closeness).max());
    foes.flatten().unwrap_or(0)
}

#[test]
fn a_clean_same_hand_word_throws_the_others_back_and_a_slip_does_not() {
    let (mut clean, mut slipped) = (facing(Kind::Guard), facing(Kind::Guard));
    assert_eq!(finish(&mut slipped, true), None);
    assert_eq!(finish(&mut clean, false), Some(Technique::Sweep));
    assert!(farthest(&clean) < farthest(&slipped));
}

#[doc = "The fury the last key of a pair wins, and the technique it does."]
fn last_key(slip: bool) -> (u32, Option<Technique>) {
    let mut game = facing(Kind::Dodger);
    let word = fight(&game).and_then(Fight::nearest).map_or_else(Vec::new, |foe| foe.word.clone());
    let [first, last] = word[..] else { unreachable!("{word:?}") };
    tap(&mut game, first);
    if slip {
        tap(&mut game, b'0');
    }
    let before = game.record().map_or(0, |record| record.fury);
    tap(&mut game, last);
    let won = game.record().map_or(0, |record| record.fury) - before;
    (won, fight(&game).and_then(|held| held.blows.last()).and_then(|blow| blow.technique))
}

#[test]
fn a_clean_pair_of_hands_fills_more_fury_and_a_slip_does_not() {
    let ((clean, twin), (slipped, none)) = (last_key(false), last_key(true));
    assert_eq!((twin, none), (Some(Technique::Twin), None));
    assert_eq!(clean, slipped + 1);
}
