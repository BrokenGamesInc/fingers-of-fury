#![doc = "Tests for the letterbox that shows one low-res frame on the window."]

use crate::blit::viewport;

#[test]
fn the_frame_scales_by_the_whole_count_that_fits() {
    let view = viewport(256, 240, 960, 600);
    assert_eq!(view, (224, 60, 512, 480), "two whole scales fit, centred");
}

#[test]
fn a_frame_that_fills_the_window_sits_at_the_origin() {
    let view = viewport(256, 240, 512, 480);
    assert_eq!(view, (0, 0, 512, 480), "two whole scales fit exactly");
}

#[test]
fn a_window_too_small_for_one_scale_still_draws_one() {
    let view = viewport(256, 240, 100, 100);
    assert_eq!(view.2, 256, "the frame is drawn one pixel to a pixel");
    assert_eq!(view.3, 240, "and one pixel to a pixel tall");
}

#[test]
fn a_frame_of_no_size_fills_the_window_instead_of_dividing_by_zero() {
    let view = viewport(0, 0, 100, 100);
    assert_eq!(view, (0, 0, 100, 100), "a frame of nothing is one pixel, scaled to fit");
}

#[test]
fn the_letterbox_keeps_the_frame_square_to_its_own_size() {
    let view = viewport(320, 240, 640, 480);
    assert_eq!(view, (0, 0, 640, 480), "two whole scales fit a 320 wide frame");
}
