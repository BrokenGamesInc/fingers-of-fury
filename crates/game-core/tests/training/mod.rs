use crate::player::tap;
use game_core::{Game, Key, Scene};

pub(crate) fn intro(game: &mut Game) {
    game.press(Key::Letter(b'F'));
    game.press(Key::Letter(b'J'));
    while let Scene::Intro(held) = game.scene() {
        let key = held.key().unwrap_or(b'F');
        tap(game, key);
    }
}

pub(crate) const fn prompt(game: &Game) -> Option<u8> {
    let Scene::Quiz(quiz) = game.scene() else { return None };
    Some(quiz.wanted)
}

pub(crate) fn answer(game: &mut Game) {
    while let Some(key) = prompt(game) {
        tap(game, key);
    }
    rest(game);
}

pub(crate) fn rest(game: &mut Game) {
    for _ in 0..50 {
        game.tick(20);
    }
}
