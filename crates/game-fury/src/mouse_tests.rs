#![doc = "Tests for where a mouse press lands on the board."]

use crate::corner::{corner_of, fit};
use crate::shapes::{Spot as Box, cells_of};
use crate::view::{Span, Spot, point_of};

#[doc = "The window the front end opens."]
const OPEN: Span = Span { wide: 960.0, tall: 600.0 };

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
    let (across, high) = point_of(Spot { x: 480.0, y: 300.0 }, OPEN);
    assert!(near(across, cells_of() / 2.0), "across was {across}");
    assert!(near(high, cells_of() / 2.0), "high was {high}");
}

#[test]
fn the_top_left_of_the_board_sits_inside_the_left_margin() {
    let (across, high) = point_of(Spot { x: 180.0, y: 0.0 }, OPEN);
    assert!(near(across, 0.0), "across was {across}");
    assert!(near(high, cells_of()), "high was {high}");
}

#[test]
fn a_press_in_the_margin_lands_left_of_the_board() {
    let (across, _) = point_of(Spot { x: 10.0, y: 300.0 }, OPEN);
    assert!(across < 0.0, "across was {across}");
}

#[test]
fn a_press_low_in_the_window_lands_low_on_the_board() {
    let (_, high) = point_of(Spot { x: 480.0, y: 600.0 }, OPEN);
    assert!(near(high, 0.0), "high was {high}");
}

#[test]
fn a_window_with_no_size_lands_every_press_off_the_board() {
    let (across, high) = point_of(Spot { x: 1.0, y: 1.0 }, Span { wide: 0.0, tall: 0.0 });
    assert!(across < 0.0 && high < 0.0, "landed on {across}, {high}");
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
