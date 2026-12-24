use super::{quads, shown};
use crate::view::Shown;
use game_core::{Arcade, Cabinet, Cue, Key, Scene};
use game_save::Progress;

const GAMES: [Cabinet; 3] = [Cabinet::Wall, Cabinet::Raid, Cabinet::Maze];

fn opened(cabinet: Cabinet, level: usize) -> Shown {
    let mut shown = shown(level);
    while shown.game.cabinet() != cabinet {
        shown.game.press(Key::Letter(b'J'));
        quads(&shown);
    }
    shown.progress = Progress::default();
    shown.game.press(Key::Tab);
    shown
}

fn arcade(shown: &Shown) -> Option<&Arcade> {
    let Scene::Arcade(arcade) = shown.game.scene() else { return None };
    Some(arcade)
}

const fn hear(shown: &mut Shown, cue: Option<Cue>) {
    if let Some(cue) = cue {
        shown.react(cue);
    }
}

fn type_and_wait(shown: &mut Shown, frame: usize) {
    if frame.is_multiple_of(13) {
        let cue = shown.game.wanted().and_then(|key| shown.game.press(Key::Letter(key)));
        hear(shown, cue);
    }
    let cue = shown.advance(20);
    hear(shown, cue);
}

fn draw_through(shown: &mut Shown) {
    for frame in 1..8000 {
        type_and_wait(shown, frame);
        if frame.is_multiple_of(40) {
            quads(shown);
        }
    }
}

#[test]
fn every_wave_and_boss_of_every_game_draws_within_the_limit() {
    for cabinet in GAMES {
        for level in [1, 6, 15] {
            draw_through(&mut opened(cabinet, level));
        }
    }
}

#[test]
fn leaving_a_mini_game_keeps_its_score_in_its_own_place() {
    for cabinet in GAMES {
        let mut shown = opened(cabinet, 2);
        for frame in 1..2000 {
            type_and_wait(&mut shown, frame);
        }
        let score = arcade(&shown).map_or(0, |arcade| arcade.run.record.score);
        assert!(shown.bank() && score > 0, "{cabinet:?}");
        for other in Cabinet::ALL {
            let best = shown.progress.best_of(other.slot(1));
            assert_eq!(best, if other == cabinet { score } else { 0 }, "{cabinet:?} {other:?}");
        }
    }
}

#[test]
fn a_lost_mini_game_is_kept_and_named_on_the_report() {
    for cabinet in GAMES {
        let mut shown = opened(cabinet, 1);
        while arcade(&shown).is_some() {
            shown.advance(50);
        }
        quads(&shown);
        let named = matches!(shown.game.scene(), Scene::Report(held) if held.cabinet == cabinet);
        assert!(named, "{cabinet:?}: {:?}", shown.game.scene());
    }
}
