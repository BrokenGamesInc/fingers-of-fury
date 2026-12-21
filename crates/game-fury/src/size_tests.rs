#![doc = "Tests for the size of the window the board is drawn in."]

use crate::size::{CUT, floor_of, whole_of};

#[test]
fn a_window_of_the_size_it_opens_at_holds_its_own_width() {
    assert_eq!(whole_of(960.0), 960, "a window 960 across holds 960 pixels");
}

#[test]
fn a_window_of_the_size_it_opens_at_holds_its_own_height() {
    assert_eq!(whole_of(600.0), 600, "a window 600 tall holds 600 pixels");
}

#[test]
fn a_full_hd_window_holds_its_own_size() {
    assert_eq!(whole_of(1920.0), 1920, "a window 1920 across holds 1920 pixels");
    assert_eq!(whole_of(1080.0), 1080, "a window 1080 tall holds 1080 pixels");
}

#[test]
fn a_window_wider_than_the_api_holds_is_clamped_to_it() {
    assert_eq!(
        whole_of(CUT * 2.0),
        i32::MAX,
        "a size past the cut is held at the top of the range"
    );
}

#[test]
fn a_size_under_a_pixel_holds_no_whole_pixel() {
    assert_eq!(floor_of(0.5), 0, "half a pixel holds no whole pixel");
}

#[test]
fn a_whole_size_holds_itself() {
    assert_eq!(floor_of(1.0), 1, "one pixel holds one");
    assert_eq!(floor_of(640.0), 640, "640 pixels hold 640");
}

#[test]
fn a_fractional_size_holds_its_whole_part() {
    assert_eq!(floor_of(1079.75), 1079, "a fractional size holds the whole part below it");
}

#[test]
fn a_size_the_api_holds_past_two_power_twenty_three_is_held() {
    assert_eq!(
        whole_of(8_388_608.0),
        8_388_608,
        "a size past two to the twenty three holds itself"
    );
}
