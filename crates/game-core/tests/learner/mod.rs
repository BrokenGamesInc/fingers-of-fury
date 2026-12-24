use game_core::{Cabinet, Game, Key, Mode, Past, Report, Scene};

#[doc = "A player whose first levels are learned and beaten, on the main menu, back at one game."]
pub(crate) fn returning(levels: usize, cabinet: Cabinet) -> Game {
    let seat = u32::try_from(cabinet.number()).unwrap_or(0);
    let past = Past { stars: vec![1; levels], learned: vec![1; levels], seat, ..Past::default() };
    Game::returning(7, past)
}

#[doc = "Types what is asked, but another key for one of them, and lets a typist's time pass."]
pub(crate) fn step(game: &mut Game, never: Option<u8>) {
    let typed = |key: u8| if Some(key) == never { b'0' } else { key };
    if let Some(key) = game.wanted().map(typed) {
        game.press(if key == b' ' { Key::Space } else { Key::Letter(key) });
    }
    pass(game, 13);
}

pub(crate) fn pass(game: &mut Game, frames: u32) {
    for _ in 0..frames {
        game.tick(20);
    }
}

pub(crate) fn type_until(game: &mut Game, never: Option<u8>, over: impl Fn(&Scene) -> bool) {
    let mut steps = 0;
    while !over(game.scene()) {
        step(game, never);
        steps += 1;
        assert!(steps < 200_000, "stuck at {:?}", game.scene());
    }
}

pub(crate) fn report(game: &mut Game, never: Option<u8>) -> Report {
    type_until(game, never, |scene| matches!(scene, Scene::Report(_)));
    pass(game, 50);
    let Scene::Report(held) = game.scene() else { unreachable!("no report") };
    let held = Report::clone(held);
    game.press(Key::Space);
    held
}

pub(crate) fn played(game: &Game) -> Option<(Cabinet, Mode)> {
    match game.scene() {
        Scene::Fight(fight) => Some((Cabinet::Fight, fight.mode)),
        Scene::Arcade(arcade) => Some((arcade.cabinet, arcade.run.mode)),
        _ => None,
    }
}

#[doc = "A player who has learned nothing, on the page of games and levels."]
pub(crate) fn novice(seed: u64, level: usize) -> Game {
    let mut game = Game::returning(seed, Past::default());
    for key in [Key::Move(1), Key::Move(1), Key::Space, Key::Move(-20)] {
        game.press(key);
    }
    game.press(Key::Move(isize::try_from(level - 1).unwrap_or(0)));
    game
}
