use crate::slips::slip;
use game_core::{Arcade, Cabinet, Game, Key, Report, Scene};

pub(crate) const SEEDS: [u64; 5] = [1, 22, 333, 4444, 55555];

#[doc = "How a simulated player types: milliseconds to a key, one slip in so many keys and the frame it is shown."]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Hands {
    pub(crate) reaction: u32,
    pub(crate) slip: u32,
    pub(crate) frame: u32,
}

pub(crate) const SHARP: Hands = Hands { reaction: 260, slip: 0, frame: 20 };

pub(crate) fn opened(cabinet: Cabinet, (seed, level): (u64, usize)) -> Game {
    let mut game = Game::new(seed, level);
    while game.cabinet() != cabinet {
        game.press(Key::Letter(b'J'));
    }
    game.press(Key::Tab);
    game
}

pub(crate) fn arcade(game: &Game) -> Option<&Arcade> {
    let Scene::Arcade(arcade) = game.scene() else { return None };
    Some(arcade)
}

fn strike(game: &mut Game, hands: Hands, count: &mut u32) {
    let Some(key) = game.wanted() else { return };
    *count += 1;
    let slipped = hands.slip > 0 && count.is_multiple_of(hands.slip);
    game.press(Key::Letter(if slipped { slip(game, key, *count) } else { key }));
    if count.is_multiple_of(9) {
        game.press(Key::Space);
    }
}

#[doc = "Plays until the run ends or the watcher has seen enough, and gives the report if it ended."]
pub(crate) fn play(
    game: &mut Game,
    hands: Hands,
    mut enough: impl FnMut(&Arcade) -> bool,
) -> Option<Report> {
    let (mut wait, mut count) = (0, 0);
    while !enough(arcade(game)?) {
        wait += hands.frame;
        if wait >= hands.reaction && game.wanted().is_some() {
            wait = 0;
            strike(game, hands, &mut count);
        }
        game.tick(hands.frame);
        if let Scene::Report(report) = game.scene() {
            return Some(Report::clone(report));
        }
    }
    None
}
