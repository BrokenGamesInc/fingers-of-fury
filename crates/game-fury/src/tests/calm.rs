use super::{quads, shown, type_one};
use crate::canvas::Area;
use crate::palette::{Colour, DIM};
use crate::view::{Quiet, Shown, draw};
use game_core::{Cue, Game, Item, Key, Past, Scene, lesson_count};

fn at_test() -> Shown {
    let mut shown = shown(4);
    shown.game.press(Key::Space);
    while !matches!(shown.game.scene(), Scene::Quiz(_)) {
        type_one(&mut shown, 1);
    }
    shown
}

#[doc = "How many marks of the faint letters are drawn on the keyboard."]
fn letters(shown: &Shown) -> usize {
    let faint = |(area, colour): &&(Area, Colour)| {
        (62.0..108.0).contains(&area.y) && colour.map(f32::to_bits) == DIM.map(f32::to_bits)
    };
    draw(shown).quads.iter().filter(faint).count()
}

#[test]
fn a_test_hides_the_letters_of_its_keyboard_until_a_slip() {
    let mut shown = at_test();
    assert_eq!(letters(&shown), 0, "the test shows where its keys are");
    shown.game.press(Key::Letter(b'0'));
    assert!(letters(&shown) > 0, "the letters never come");
}

#[test]
fn a_calm_game_never_shakes_or_flashes_and_the_save_keeps_it() {
    let mut shown = shown(1);
    shown.feel.quiet.calm = true;
    for cue in [Cue::Hurt, Cue::Wrong, Cue::Fury] {
        shown.react(cue);
    }
    assert_eq!((shown.feel.shake, shown.feel.flash), (0, 0));
    shown.bank();
    let kept = game_save::decode(&game_save::encode(&shown.progress));
    assert!(matches!(Quiet::of_row(&kept.off), Quiet { muted: false, calm: true }));
}

#[test]
fn a_held_run_says_so() {
    let mut shown = shown(1);
    shown.game.press(Key::Tab);
    let plain = quads(&shown);
    shown.game.hold();
    assert!(quads(&shown) > plain);
}

#[test]
fn every_new_page_draws() {
    let past = Past { learned: vec![1; lesson_count()], ..Past::default() };
    let mut shown = Shown { game: Game::returning(3, past).on_day(9), ..shown(1) };
    shown.game.press(Key::Space);
    for frame in 1..200 {
        type_one(&mut shown, frame);
        quads(&shown);
        shown.advance(50);
    }
    assert!(matches!(shown.game.scene(), Scene::Report(_)));
    assert!(shown.keep() && shown.progress.warmed == 9, "the warm-up was not saved");
}

#[test]
fn escape_goes_from_a_run_to_the_levels_to_the_main_menu_and_stays() {
    let mut shown = shown(9);
    shown.game.press(Key::Tab);
    shown.game.press(Key::Escape);
    assert!(shown.game.paused() && matches!(shown.game.scene(), Scene::Fight(_)));
    shown.game.press(Key::Escape);
    assert!(matches!(shown.game.scene(), Scene::Menu) && shown.game.lesson() == 8);
    for _ in 0..2 {
        shown.game.press(Key::Escape);
        assert!(matches!(shown.game.scene(), Scene::Title(Item::Levels)));
    }
}
