#![forbid(unsafe_code)]
#![doc = "How fast attackers come: early hits in a row speed them up, late ones and slips change nothing, and a hurt slows them down."]

use game_core::{Fight, Foe, Game, Key, Kind, Scene};

const AT_ONCE: u32 = 0;
const LATE: u32 = 600;

fn fight(game: &Game) -> Option<&Fight> {
    if let Scene::Fight(fight) = game.scene() { Some(fight) } else { None }
}

fn started() -> Game {
    let mut game = Game::new(3, 1);
    game.press(Key::Tab);
    game
}

fn right(game: &Game) -> u32 {
    game.record().map_or(0, |record| record.tally.right)
}

fn newest(game: &Game) -> Option<Foe> {
    fight(game)?.foes.iter().max_by_key(|foe| foe.number).cloned()
}

fn lives(game: &Game) -> u32 {
    game.record().map_or(0, |record| record.lives)
}

#[doc = "Strikes the nearest attacker once it is this close, lets a frame pass and gives the attacker that came in it."]
fn comes(game: &mut Game, from: u32) -> Option<Foe> {
    let last = newest(game).map(|foe| foe.number);
    let ripe = fight(game).and_then(Fight::nearest).filter(|foe| foe.closeness() >= from);
    if let Some(key) = ripe.and_then(Foe::wants) {
        game.press(Key::Letter(key));
    }
    game.tick(20);
    newest(game).filter(|foe| Some(foe.number) > last)
}

#[doc = "The milliseconds an attacker takes in a fight this hot. A boss has a pace of its own."]
fn travel(game: &Game, kind: Kind, heat: u32) -> Option<u32> {
    let calm = match kind {
        Kind::Grunt => 5000,
        Kind::Runner => 3200,
        Kind::Guard => 6500,
        Kind::Dodger => 5500,
        Kind::Boss => return None,
    };
    let level = fight(game)?.stage;
    Some((calm * 100 / (100 + 3 * level + 30 * heat)).max(1000))
}

#[doc = "Plays a whole run and checks the pace of every attacker against the heat it should have."]
fn paced(from: u32, heat: impl Fn(&Game) -> u32) {
    let mut game = started();
    while fight(&game).is_some() {
        let Some(foe) = comes(&mut game, from) else { continue };
        let due = travel(&game, foe.kind, heat(&game)).unwrap_or(foe.travel);
        assert_eq!(foe.travel, due, "{foe:?} after {} right keys", right(&game));
    }
    assert!(right(&game) == 0, "the run never ended");
}

#[test]
fn every_forty_early_hits_after_the_first_make_the_attackers_faster_up_to_a_limit() {
    paced(AT_ONCE, |game| (right(game).saturating_sub(1) / 40).min(8));
}

#[test]
fn late_hits_never_make_the_attackers_faster() {
    paced(LATE, |_| 0);
}

const FRAMES: u32 = 100_000;

fn after_a_hundred_early_hits() -> Game {
    let mut game = started();
    for _ in 0..FRAMES {
        if right(&game) < 100 {
            comes(&mut game, AT_ONCE);
        }
    }
    assert!(right(&game) >= 100, "a hundred right keys never came");
    game
}

#[doc = "Checks the next attacker that comes while the player fights on."]
fn next_has(mut game: Game, heat: u32) {
    let next = (0..1000).find_map(|_| comes(&mut game, AT_ONCE));
    let next = next.filter(|foe| foe.kind != Kind::Boss);
    let due = next.as_ref().and_then(|foe| travel(&game, foe.kind, heat));
    assert!(due.is_some(), "no attacker came");
    assert_eq!(next.map(|foe| foe.travel), due, "the heat is not {heat}");
}

#[test]
fn a_slip_does_not_slow_the_attackers_down() {
    let mut game = after_a_hundred_early_hits();
    for _ in 0..FRAMES {
        if newest(&game).is_none() {
            game.tick(20);
        }
    }
    assert!(newest(&game).is_some(), "no attacker came");
    game.press(Key::Letter(b'0'));
    assert_eq!(game.record().map(|record| record.tally.combo), Some(0), "it was no slip");
    next_has(game, 2);
}

#[test]
fn a_hurt_halves_the_heat() {
    let mut game = after_a_hundred_early_hits();
    let before = lives(&game);
    while lives(&game) == before {
        game.tick(20);
    }
    assert_eq!(lives(&game) + 1, before, "a hurt costs one life");
    next_has(game, 1);
}
