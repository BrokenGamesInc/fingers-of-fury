use game_core::{Game, Scene, keys_of};

fn learned(game: &Game) -> Vec<u8> {
    let level = match game.scene() {
        Scene::Fight(fight) => fight.keys_lesson(),
        Scene::Arcade(arcade) => arcade.run.level(),
        _ => game.lesson(),
    };
    keys_of(level)
}

#[doc = "A slip as a real hand makes it: another key of the level, which may start something else on the board."]
pub(crate) fn slip(game: &Game, wanted: u8, count: u32) -> u8 {
    let others: Vec<u8> = learned(game).into_iter().filter(|key| *key != wanted).collect();
    let stirred = usize::try_from(count.wrapping_mul(2_654_435_761) >> 16).unwrap_or(0);
    let at = stirred % others.len().max(1);
    others.get(at).copied().unwrap_or(b'0')
}
