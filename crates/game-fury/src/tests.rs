use crate::app::key_of;
use crate::canvas::Canvas;
use crate::canvas::area;
use crate::font::ORDER;
use crate::gpu::{corners, fit};
use crate::synth::{note, wav};
use crate::view::{Feel, Shown, draw};
use game_core::{Cue, Game, Key, Scene, number, text};
use game_save::Progress;
use miniquad::KeyCode;

fn shown(game: Game) -> Shown {
    let progress = Progress { passed: true, best: 90 };
    Shown { game, feel: Feel { clock: 0, flash: 100, burst: 100 }, progress }
}

fn tap(game: &mut Game, letter: u8) {
    game.press(Key::Letter(letter));
    game.release(Key::Letter(letter));
}

fn frames(mut game: Game) -> usize {
    let mut drawn = 0;
    for frame in 0..4000 {
        drawn += usize::from(!draw(shown(game)).quads.is_empty());
        if frame % 40 == 0 {
            tap(&mut game, if frame % 80 == 0 { b'F' } else { b'J' });
        }
        game.tick(50);
    }
    drawn
}

#[test]
fn every_screen_draws_something() {
    let mut game = Game::new(3);
    assert_ne!(draw(shown(game)).quads, Vec::new());
    game.press(Key::Space);
    assert_ne!(draw(shown(game)).quads, Vec::new());
    let game = placed();
    assert!(matches!(game.scene(), Scene::Play(_)));
    assert_eq!(frames(game), 4000);
}

#[test]
fn every_letter_of_the_lesson_text_is_in_the_font() {
    let names = ["title", "start", "best", "place_left", "place_right", "place_both"];
    let more =
        ["place_ready", "feel", "catch", "passed", "again", "caught", "next", "back", "sound"];
    for name in names.into_iter().chain(more) {
        let line = text(name);
        assert!(!line.is_empty(), "{name} is missing");
        let drawable = |byte: u8| byte == b' ' || ORDER.contains(&byte);
        assert!(line.bytes().all(drawable), "{name} has a letter with no glyph");
    }
    assert!(number("pass_percent") > 0);
}

#[test]
fn the_board_keeps_its_shape_in_a_window_of_any_shape() {
    let corners = fit((1000.0, 1000.0)).corners(area(0.0, 0.0, (320.0, 180.0)));
    let [[left, top], [right, _], [_, low], _] = corners;
    assert!(((right - left) / (top - low) - 16.0 / 9.0).abs() < 0.001);
}

#[test]
fn letters_space_and_escape_are_keys() {
    assert_eq!(key_of(KeyCode::F), Some(Key::Letter(b'F')));
    assert_eq!(key_of(KeyCode::Space), Some(Key::Space));
    assert_eq!(key_of(KeyCode::Escape), Some(Key::Escape));
    assert_eq!(key_of(KeyCode::F1), None);
}

#[test]
fn a_sound_is_a_wav_of_its_own_length() {
    let held = wav(&[note(440, 100)]);
    assert_eq!(&held[..4], b"RIFF");
    assert_eq!(held.len(), 44 + 4410 * 2);
}

fn placed() -> Game {
    let mut game = Game::new(5);
    game.press(Key::Space);
    tap(&mut game, b'F');
    tap(&mut game, b'J');
    game.press(Key::Letter(b'F'));
    game.press(Key::Letter(b'J'));
    game.press(Key::Space);
    game
}

fn played_out(shown: &mut Shown) -> usize {
    let mut kept = 0;
    for frame in 0..20_000 {
        if frame % 20 == 0 {
            tap(&mut shown.game, if frame % 40 == 0 { b'F' } else { b'J' });
        }
        let cue = shown.advance(50);
        kept += usize::from(cue.is_some_and(|cue| shown.react(cue)));
    }
    kept
}

#[test]
fn a_finished_lesson_is_kept_once() {
    let mut shown = shown(placed());
    shown.progress = Progress::default();
    assert_eq!(played_out(&mut shown), 1);
    assert!(shown.progress.best > 0 && !shown.progress.passed);
    assert_ne!(draw(shown).quads, Vec::new());
}

#[test]
fn a_mistake_flashes_and_the_flash_fades() {
    let mut shown = shown(Game::new(1));
    shown.feel = Feel::default();
    assert!(!shown.react(Cue::Wrong));
    assert!(shown.feel.flash > 0);
    shown.advance(1000);
    assert_eq!(shown.feel.flash, 0);
}

#[test]
fn every_quad_becomes_four_corners_of_its_colour() {
    let mut canvas = Canvas::default();
    canvas.rect(area(0.0, 0.0, (1.0, 1.0)), [0.5; 4]);
    assert_eq!(corners(&canvas, fit((320.0, 180.0))).len(), 4);
}

#[test]
fn every_step_of_hand_placement_draws() {
    let mut game = Game::new(9);
    game.press(Key::Space);
    let mut seen = Vec::new();
    for letter in *b"FJFJ" {
        let mut now = shown(game);
        now.react(Cue::Placed);
        seen.push(draw(now).quads.len());
        game.press(Key::Letter(letter));
    }
    seen.push(draw(shown(game)).quads.len());
    assert!(seen.iter().all(|quads| *quads > 100), "{seen:?}");
}

#[test]
fn a_spoiled_star_and_a_first_title_draw() {
    let mut fresh = shown(Game::new(2));
    fresh.progress = Progress::default();
    assert_ne!(draw(fresh).quads, Vec::new());
    let mut game = placed();
    for _ in 0..10 {
        game.tick(50);
    }
    tap(&mut game, b'G');
    assert_ne!(draw(shown(game)).quads, Vec::new());
}
