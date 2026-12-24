#![forbid(unsafe_code)]
#![doc = "What a mistake costs, what is not a mistake, and how a run ends."]

use game_core::{Cue, FOCUS, Fight, Foe, Game, Key, Scene};

fn started() -> Game {
    let mut game = Game::new(3, 1);
    game.press(Key::Tab);
    game
}

fn fight(game: &Game) -> Option<&Fight> {
    let Scene::Fight(fight) = game.scene() else { return None };
    Some(fight)
}

fn wait_until(game: &mut Game, ready: impl Fn(&Fight) -> bool) {
    while fight(game).is_some_and(|fight| !ready(fight)) {
        game.tick(20);
    }
}

#[test]
fn a_key_on_an_empty_field_is_not_a_mistake() {
    let mut game = started();
    wait_until(&mut game, |fight| fight.card.is_none());
    assert!(fight(&game).is_some_and(|fight| fight.foes.is_empty()), "a foe is there already");
    assert_eq!(game.press(Key::Letter(b'F')), None);
    let record = fight(&game).map(|fight| (fight.record.focus, fight.record.tally.wrong));
    assert_eq!(record, Some((FOCUS, 0)));
}

#[test]
fn a_wrong_key_with_a_foe_on_the_field_is_a_mistake() {
    let mut game = started();
    wait_until(&mut game, |fight| !fight.foes.is_empty());
    assert_eq!(game.press(Key::Letter(b'0')), Some(Cue::Wrong));
    assert!(fight(&game).is_some_and(|fight| fight.record.focus < FOCUS), "focus was not drained");
}

fn clear_the_wave(game: &mut Game) {
    while let Some(held) = fight(game).filter(|fight| fight.wave == 0) {
        if let Some(key) = held.nearest().and_then(Foe::wants) {
            game.press(Key::Letter(key));
        }
        game.tick(20);
    }
}

fn first_bonus(mistakes: u32) -> Option<(u32, u32)> {
    let mut game = started();
    wait_until(&mut game, |fight| !fight.foes.is_empty());
    for _ in 0..mistakes {
        game.press(Key::Letter(b'0'));
    }
    clear_the_wave(&mut game);
    fight(&game).map(|fight| (fight.record.lives, fight.bonus))
}

#[test]
fn a_life_lost_to_empty_focus_ends_the_no_damage_bonus() {
    assert_eq!(first_bonus(4), Some((3, 1000)));
    assert_eq!(first_bonus(5), Some((2, 0)));
}

fn beaten() -> (Game, Option<Cue>) {
    let mut game = started();
    let mut last = None;
    while fight(&game).is_some() {
        last = game.tick(20).or(last);
    }
    (game, last)
}

#[test]
fn losing_the_last_life_is_a_hurt_and_not_a_win() {
    assert_eq!(beaten().1, Some(Cue::Hurt));
}

#[test]
fn a_key_struck_as_the_run_ends_does_not_skip_the_report() {
    let (mut game, _) = beaten();
    game.press(Key::Space);
    game.tick(20);
    game.press(Key::Space);
    assert!(matches!(game.scene(), Scene::Report(_)), "the report was skipped");
    for _ in 0..50 {
        game.tick(20);
    }
    game.press(Key::Space);
    assert!(matches!(game.scene(), Scene::Menu), "the report never closes");
}

#[test]
fn the_pause_after_a_knockout_counts_as_time_played() {
    let mut game = started();
    let (mut faced, mut frame) = (0, 0);
    while let Some(held) = fight(&game).filter(|fight| fight.stage == 0) {
        let key = held.nearest().and_then(Foe::wants);
        faced += if held.foes.is_empty() { 0 } else { 20 };
        game.tick(20);
        assert_eq!(fight(&game).map(|fight| fight.record.tally.ms), Some(faced));
        frame += 1;
        if let Some(key) = key.filter(|_| frame % 15 == 0) {
            game.press(Key::Letter(key));
        }
    }
    assert!(faced > 0, "no attacker was ever faced");
}
