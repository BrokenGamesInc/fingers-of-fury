use crate::app::key_of;
use crate::canvas::{Canvas, area};
use crate::font::ORDER;
use crate::gpu::{corners, fit};
use crate::synth::{note, wav};
use crate::view::foes::label_left;
use crate::view::{Feel, Shown, draw};
use game_core::{Cue, Game, Key, Scene, lesson_count, text};
use game_save::Progress;
use miniquad::KeyCode;

fn shown(unlocked: usize) -> Shown {
    let mut progress = Progress::default();
    progress.record(unlocked, (0, 90));
    Shown { game: Game::new(5, unlocked), feel: Feel::default(), progress }
}

fn quads(shown: &Shown) -> usize {
    let held = draw(shown).quads.len();
    assert!(held > 0 && held < 8192, "{held} quads");
    held
}

fn wanted(game: &Game) -> Option<u8> {
    match game.scene() {
        Scene::Intro(intro) => intro.key(),
        Scene::Quiz(quiz) => Some(quiz.wanted),
        Scene::Fight(fight) => fight.nearest().and_then(game_core::Foe::wants),
        _ => None,
    }
}

fn type_one(shown: &mut Shown, frame: usize) {
    let Some(wanted) = wanted(&shown.game) else { return };
    let key = if frame.is_multiple_of(130) { b'Q' } else { wanted };
    let cue = shown.game.press(Key::Letter(key));
    if let Some(cue) = cue {
        shown.react(cue);
    }
    shown.game.release(Key::Letter(key));
}

fn step(shown: &mut Shown, frame: usize) {
    if frame.is_multiple_of(10) {
        type_one(shown, frame);
    }
    if matches!(shown.game.scene(), Scene::Report(_)) && frame.is_multiple_of(50) {
        shown.game.press(Key::Space);
    }
}

fn step_clean(shown: &mut Shown, frame: usize) {
    if frame.is_multiple_of(5) {
        type_one(shown, 1);
    }
    shown.advance(50);
    if frame.is_multiple_of(9) {
        quads(shown);
    }
}

fn play(shown: &mut Shown, frames: usize) -> usize {
    let mut saved = 0;
    for frame in 1..frames {
        step(shown, frame);
        if let Some(cue) = shown.advance(50) {
            shown.react(cue);
        }
        saved += usize::from(shown.keep());
        if frame.is_multiple_of(7) {
            quads(shown);
        }
    }
    saved
}

#[test]
fn every_phase_of_every_lesson_draws_within_the_limit() {
    for lesson in 1..=lesson_count() {
        let mut shown = shown(lesson);
        quads(&shown);
        shown.game.press(Key::Tab);
        shown.game.press(Key::Letter(b'F'));
        quads(&shown);
        shown.game.press(Key::Letter(b'J'));
        play(&mut shown, 2500);
    }
}

#[test]
fn a_real_fight_is_kept() {
    let mut shown = shown(1);
    shown.progress = Progress::default();
    shown.game.press(Key::Space);
    assert!(play(&mut shown, 8000) >= 1);
    assert!(shown.progress.best_of(0) > 0);
}

#[test]
fn a_hurt_shakes_and_the_shake_fades() {
    let mut shown = shown(1);
    shown.react(Cue::Hurt);
    assert!(shown.feel.shake > 0 && shown.feel.flash > 0);
    quads(&shown);
    shown.advance(1000);
    assert_eq!((shown.feel.shake, shown.feel.flash), (0, 0));
}

#[test]
fn every_letter_of_the_game_text_is_in_the_font() {
    let names = ["title", "pick", "locked", "best", "hold", "bump", "press", "homeF", "homeJ"];
    let arcade = ["level", "wave", "boss", "newkeys", "flawless", "fury", "unleash", "close", "hi"];
    let more = ["home", "reach", "quiz", "quizfail", "practice", "score", "combo", "focus"];
    let last = ["accuracy", "speed", "chain", "weak", "rank", "won", "lost", "ready", "again"];
    let rest = ["next", "back", "sound", "finger0", "finger7", "words", "lessons", "passed"];
    let places = ["world0", "world1", "world2", "boss0", "boss1", "boss2", "champion", "master"];
    let names = names.into_iter().chain(places).chain(["up", "down"]);
    for name in names.chain(arcade).chain(more).chain(last).chain(rest) {
        let drawable = |byte: u8| byte == b' ' || ORDER.contains(&byte);
        assert!(!text(name).is_empty() && text(name).bytes().all(drawable), "{name}");
    }
}

#[test]
fn the_board_keeps_its_shape_in_a_window_of_any_shape() {
    let corners = fit((1000.0, 1000.0)).corners(area(0.0, 0.0, (320.0, 180.0)));
    let [[left, top], [right, _], [_, low], _] = corners;
    assert!(((right - left) / (top - low) - 16.0 / 9.0).abs() < 0.001);
}

#[test]
fn the_keys_of_the_game_are_read() {
    assert_eq!(key_of(KeyCode::F), Some(Key::Letter(b'F')));
    assert_eq!(key_of(KeyCode::Semicolon), Some(Key::Letter(b';')));
    assert_eq!(key_of(KeyCode::Down), Some(Key::Move(1)));
    assert_eq!(key_of(KeyCode::Left), Some(Key::Move(-5)));
    assert_eq!(key_of(KeyCode::Comma), Some(Key::Letter(b',')));
    assert_eq!(key_of(KeyCode::Period), Some(Key::Letter(b'.')));
    assert_eq!(key_of(KeyCode::Slash), Some(Key::Letter(b'/')));
    assert_eq!(key_of(KeyCode::Space), Some(Key::Space));
    assert_eq!(key_of(KeyCode::Tab), Some(Key::Tab));
    assert_eq!(key_of(KeyCode::Escape), Some(Key::Escape));
    assert_eq!(key_of(KeyCode::F1), None);
}

#[test]
fn a_sound_is_a_wav_of_its_own_length() {
    let held = wav(&[note(440, 100)]);
    assert_eq!(&held[..4], b"RIFF");
    assert_eq!(held.len(), 44 + 4410 * 2);
}

#[test]
fn every_quad_becomes_four_corners_of_its_colour() {
    let mut canvas = Canvas::default();
    canvas.rect(area(0.0, 0.0, (1.0, 1.0)), [0.5; 4]);
    assert_eq!(corners(&canvas, fit((320.0, 180.0))).len(), 4);
}

#[test]
fn a_word_stays_whole_on_screen_however_far_its_foe_is() {
    for centre in [-4.0, 12.0, 160.0, 332.0] {
        let left = label_left(centre, 48.0);
        assert!(left >= 4.0 && left + 48.0 <= 316.0, "{centre}: {left}");
    }
}

#[test]
fn the_champion_screen_and_every_boss_draw_within_the_limit() {
    let mut shown = shown(lesson_count());
    shown.game.press(Key::Space);
    let champion =
        |shown: &Shown| matches!(shown.game.scene(), Scene::Report(held) if held.champion);
    for frame in 1..40_000 {
        step_clean(&mut shown, frame);
        if champion(&shown) {
            break;
        }
    }
    assert!(champion(&shown), "the last boss never fell");
    quads(&shown);
}

#[test]
fn leaving_a_run_keeps_its_score() {
    let mut shown = shown(1);
    shown.progress = Progress::default();
    shown.game.press(Key::Space);
    play(&mut shown, 200);
    shown.bank();
    assert!(shown.progress.best_of(0) > 0);
}
