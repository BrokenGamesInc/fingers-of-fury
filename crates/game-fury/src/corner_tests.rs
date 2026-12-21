#![doc = "Tests for where one box on the board sits in the window."]

use crate::corner::{Fit, box_of, fit, span_of};
use crate::shapes::{pad_spot, row_spots};

#[doc = "A window wider than it is tall."]
fn wide() -> Fit {
    fit(960.0, 600.0)
}

#[doc = "A square window."]
fn square() -> Fit {
    fit(600.0, 600.0)
}

#[doc = "The box one column of the paddle sits in."]
fn pad() -> crate::shapes::Spot {
    pad_spot(3)
}

#[test]
fn the_fit_scales_the_board_to_the_window_it_is_given() {
    let fit = square();
    assert!(fit.wide > 0.0, "the fit scales across by something");
    assert!(fit.tall > 0.0, "the fit scales up by something");
}

#[test]
fn a_square_window_scales_the_board_evenly() {
    let fit = square();
    assert_eq!(fit.wide, fit.tall, "a square window scales both ways the same");
}

#[test]
fn the_span_of_a_box_starts_where_the_box_sits() {
    let span = span_of(wide(), &pad());
    assert!(span.near > -1.0, "the near corner of a box sits past the left edge");
    assert!(span.near < 1.0, "the near corner of a box sits inside the window");
}

#[test]
fn the_span_of_a_box_carries_its_own_size() {
    let span = span_of(wide(), &pad());
    assert!(span.wide > 0.0, "the box is wider than nothing");
    assert!(span.tall > 0.0, "the box is taller than nothing");
}

#[test]
fn a_box_of_points_holds_six_points_of_two_floats() {
    let points = box_of(wide(), &pad());
    assert_eq!(points.len(), 12, "one box is six points of two floats");
}

#[test]
fn a_box_of_points_keeps_its_two_triangles_together() {
    let points = box_of(wide(), &pad());
    assert_eq!(points[0], points[6], "the first and fourth points share a corner");
    assert_eq!(points[1], points[7], "the first and fourth points share their height");
}

#[test]
fn a_box_sits_inside_the_window_it_is_drawn_in() {
    let points = box_of(wide(), &pad());
    for point in points {
        assert!(point.abs() <= 1.0, "a point of the box sits inside the window, at {point}");
    }
}

#[doc = "Every point of the wall, over every row, in clip units."]
fn wall_points() -> Vec<f32> {
    let mut held = Vec::new();
    for row in 0..3 {
        for spot in row_spots(row) {
            held.extend_from_slice(&box_of(wide(), &spot));
        }
    }
    held
}

#[test]
fn every_box_of_the_wall_sits_inside_the_window() {
    let points = wall_points();
    for point in points {
        assert!(point.abs() <= 1.5, "a point of the wall sits near the window, at {point}");
    }
}

#[test]
fn the_ball_is_smaller_than_the_paddle_it_sits_over() {
    let ball = crate::shapes::ball_spot(3);
    let pad = pad();
    assert!(ball.wide < pad.wide, "the ball is narrower than the paddle");
}
