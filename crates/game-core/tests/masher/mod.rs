use game_core::{Game, Key, Report, Scene};

const TURNS: u32 = 90_000;

#[doc = "Plays a run by pressing the same keys over and over, one every tenth of a second."]
pub(crate) fn mashed(mut game: Game, keys: &[u8]) -> Report {
    let mut presses = keys.iter().cycle();
    for turn in 0..TURNS {
        if let Scene::Report(report) = game.scene() {
            return Report::clone(report);
        }
        if let Some(key) = turn.is_multiple_of(5).then(|| presses.next()).flatten() {
            game.press(if *key == b' ' { Key::Space } else { Key::Letter(*key) });
        }
        game.tick(20);
    }
    unreachable!("mashing never ended")
}
