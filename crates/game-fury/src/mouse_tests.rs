#![doc = "Tests for where a mouse press lands on the board."]

use crate::corner::{Fit, corner_of, fit};
use crate::frames::Res;
use crate::shapes::{Spot as Box, cells_of};
use crate::view::{Span, Spot, point_of};

#[doc = "The window the front end opens."]
const OPEN: Span = Span { wide: 960.0, tall: 600.0 };

#[doc = "The frame every page draws into when it names none."]
const NES: Res = Res { wide: 256, tall: 240 };

#[doc = "The fit of the frame every page draws into when it names none."]
fn board_fit() -> Fit {
    fit(256.0, 240.0)
}

#[doc = "Whether two counts of cells are the same to a hundredth of a cell."]
fn near(first: f32, second: f32) -> bool {
    (first - second).abs() < 0.01
}

#[doc = "A box of no size at one place on the board."]
fn at(across: f32, high: f32) -> Box {
    Box { across, high, wide: 0.0, tall: 0.0, tint: [0.0; 4] }
}

#[test]
fn the_middle_of_the_window_is_the_middle_of_the_board() {
    let (across, high) = point_of(Spot { x: 480.0, y: 300.0 }, OPEN, NES, board_fit());
    assert!(near(across, cells_of() / 2.0), "across was {across}");
    assert!(near(high, cells_of() / 2.0), "high was {high}");
}

#[test]
fn the_top_left_of_the_board_lands_on_its_first_cell() {
    let (across, high) = point_of(Spot { x: 240.0, y: 60.0 }, OPEN, NES, board_fit());
    assert!(near(across, 0.0), "across was {across}");
    assert!(near(high, cells_of()), "high was {high}");
}

#[test]
fn a_press_in_the_margin_lands_left_of_the_board() {
    let (across, _) = point_of(Spot { x: 10.0, y: 300.0 }, OPEN, NES, board_fit());
    assert!(across < 0.0, "across was {across}");
}

#[test]
fn a_press_on_the_floor_of_the_board_lands_on_its_first_row() {
    let (_, high) = point_of(Spot { x: 480.0, y: 540.0 }, OPEN, NES, board_fit());
    assert!(near(high, 0.0), "high was {high}");
}

#[test]
fn a_window_with_no_size_lands_every_press_off_the_board() {
    let (across, high) =
        point_of(Spot { x: 1.0, y: 1.0 }, Span { wide: 0.0, tall: 0.0 }, NES, board_fit());
    assert!(across < 0.0 && high < 0.0, "landed on {across}, {high}");
}

#[test]
fn a_page_that_picks_its_own_frame_maps_its_own_board() {
    let res = Res { wide: 320, tall: 240 };
    let fit = fit(320.0, 240.0);
    let span = Span { wide: 640.0, tall: 480.0 };
    let (across, high) = point_of(Spot { x: 80.0, y: 480.0 }, span, res, fit);
    assert!(near(across, 0.0), "across was {across}");
    assert!(near(high, 0.0), "high was {high}");
}

#[test]
fn the_board_sits_in_the_middle_of_a_wide_window() {
    let fit = fit(960.0, 600.0);
    let left = corner_of(fit, &at(0.0, 0.0))[0];
    let right = corner_of(fit, &at(cells_of(), 0.0))[0];
    assert!(near(left, -right), "the edges were {left} and {right}");
    assert!(near(right, 0.625), "the right edge was {right}");
}

#[test]
fn the_board_fills_a_wide_window_from_floor_to_top() {
    let fit = fit(960.0, 600.0);
    let low = corner_of(fit, &at(0.0, 0.0))[1];
    let top = corner_of(fit, &at(0.0, cells_of()))[1];
    assert!(near(low, -1.0) && near(top, 1.0), "the edges were {low} and {top}");
}
