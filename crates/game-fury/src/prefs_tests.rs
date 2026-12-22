#![doc = "Tests for the settings kept between runs."]

use crate::options::{Held, LAYOUTS, SIZES};
use crate::prefs::{decode, encode};

#[test]
fn settings_survive_a_round_trip_through_text() {
    for size in 0..SIZES.len() {
        for layout in 0..LAYOUTS.len() {
            let held = Held { size, layout };
            assert_eq!(decode(&encode(held)), held, "size {size} layout {layout}");
        }
    }
}

#[test]
fn a_text_that_is_not_settings_decodes_to_the_defaults() {
    for text in ["", "   ", "x y", "-1 -1", "1.5 2", "garbage"] {
        assert_eq!(decode(text), Held::default(), "{text:?} gives the defaults");
    }
}

#[test]
fn a_place_past_the_end_of_a_setting_falls_back_to_its_first() {
    let held = decode("99 99");
    assert_eq!(held, Held::default(), "out of range places give the defaults");
}

#[test]
fn one_good_number_keeps_its_place_and_the_other_falls_back() {
    let held = decode("1 99");
    assert_eq!(held, Held { size: 1, layout: 0 }, "the size is kept");
}

#[test]
fn the_settings_file_sits_beside_the_save_file() {
    assert_eq!(crate::prefs::path().parent(), game_save::path().parent(), "one folder");
}
