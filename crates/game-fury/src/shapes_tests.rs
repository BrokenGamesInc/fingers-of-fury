#![doc = "Tests for where each box on the board sits, in cells."]

use crate::shapes::{PAD, ROUND, ROWS, Spot, TOP, WIDE, ball_spot, cells_of, pad_spot, row_spots};

#[doc = "The spot one column of the paddle sits in."]
fn pad() -> Spot {
    pad_spot(3)
}

#[doc = "The spot the ball sits in over one column."]
fn ball() -> Spot {
    ball_spot(3)
}

#[doc = "The seven boxes one row of the wall holds."]
fn row() -> [Spot; 7] {
    row_spots(0)
}

#[doc = "The board holds seven cells across."]
#[test]
fn the_board_holds_seven_cells_across() {
    assert_eq!(cells_of(), 7.0, "the board holds seven cells across");
}

#[doc = "The paddle sits near the floor."]
#[test]
fn the_paddle_sits_near_the_floor() {
    let spot = pad();
    assert!(spot.high > 0.0, "the paddle sits above the floor");
    assert!(spot.high + spot.tall < ball().high, "the paddle sits under the ball");
}

#[doc = "The paddle is wider than it is tall."]
#[test]
fn the_paddle_is_wider_than_it_is_tall() {
    let spot = pad();
    assert!(spot.wide > spot.tall, "the paddle is wider than it is tall");
}

#[doc = "The paddle holds the width and height it was given."]
#[test]
fn the_paddle_holds_its_given_size() {
    let spot = pad();
    let wide = spot.wide;
    let tall = spot.tall;
    assert!((wide - WIDE).abs() < 0.001, "the paddle is as wide as it was given");
    assert!((tall - PAD).abs() < 0.001, "the paddle is as tall as it was given");
}

#[doc = "The ball sits above the paddle."]
#[test]
fn the_ball_sits_above_the_paddle() {
    assert!(ball().high > pad().high, "the ball sits above the paddle");
}

#[doc = "The ball sits below the wall."]
#[test]
fn the_ball_sits_below_the_wall() {
    assert!(ball().high < TOP, "the ball sits below the wall");
}

#[doc = "The ball is smaller than the paddle."]
#[test]
fn the_ball_is_smaller_than_the_paddle() {
    let spot = ball();
    assert!(spot.wide < pad().wide, "the ball is narrower than the paddle");
    assert!(spot.tall <= pad().tall, "the ball is no taller than the paddle");
}

#[doc = "The ball is a square."]
#[test]
fn the_ball_is_a_square() {
    let spot = ball();
    let wide = spot.wide;
    let tall = spot.tall;
    assert!((wide - ROUND).abs() < 0.001, "the ball is as wide as it was given");
    assert!((tall - ROUND).abs() < 0.001, "the ball is as tall as it was given");
}

#[doc = "One row of the wall holds seven boxes."]
#[test]
fn one_row_of_the_wall_holds_seven_boxes() {
    assert_eq!(row().len(), 7, "one row of the wall holds seven boxes");
}

#[doc = "The boxes of one row sit at one height."]
#[test]
fn the_boxes_of_one_row_sit_at_one_height() {
    let first = row()[0].high;
    for spot in row() {
        assert_eq!(spot.high, first, "every box of a row sits at one height");
    }
}

#[doc = "The wall holds three rows."]
#[test]
fn the_wall_holds_three_rows() {
    assert_eq!(ROWS, 3, "the wall holds three rows of blocks");
}

#[doc = "Each row of the wall sits higher than the one below it."]
#[test]
fn each_row_of_the_wall_sits_above_the_one_below_it() {
    let low = row_spots(0)[0].high;
    let mid = row_spots(1)[0].high;
    let high = row_spots(2)[0].high;
    assert!(low < mid && mid < high, "each row sits above the one below it");
}

#[doc = "The boxes of one column share one across."]
#[test]
fn the_boxes_of_one_column_share_one_across() {
    let first = row()[0].across;
    assert_eq!(row()[1].across, first + 1.0, "the second box sits one cell right");
    assert_eq!(row()[6].across, first + 6.0, "the last box sits six cells right");
}

#[doc = "Every box of the wall sits inside the board."]
#[test]
fn every_box_of_the_wall_sits_inside_the_board() {
    let cells = cells_of();
    for index in 0..ROWS {
        for spot in row_spots(index) {
            assert!(spot.across >= 0.0, "a box sits right of the board edge");
            assert!(spot.across + spot.wide <= cells, "a box sits inside the board edge");
            assert!(spot.high >= 0.0, "a box sits above the board floor");
        }
    }
}

#[doc = "The paddle sits inside the board."]
#[test]
fn the_paddle_sits_inside_the_board() {
    let spot = pad();
    assert!(spot.across >= 0.0, "the paddle sits right of the board edge");
    assert!(spot.across + spot.wide <= cells_of(), "the paddle sits inside the board");
}

#[doc = "The ball sits inside the board."]
#[test]
fn the_ball_sits_inside_the_board() {
    let spot = ball();
    assert!(spot.across >= 0.0, "the ball sits right of the board edge");
    assert!(spot.across + spot.wide <= cells_of(), "the ball sits inside the board");
}
