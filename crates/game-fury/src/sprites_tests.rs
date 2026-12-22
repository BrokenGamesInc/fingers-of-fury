#![doc = "Tests for the pixel art stamp: runs of one colour become one box."]

use crate::sprites::{Art, Origin, spots_of};

const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

#[doc = "A two by three picture with a gap in it."]
const ART: Art = Art { rows: &["rr.", "rbb", "..b"], palette: &[(b'r', RED), (b'b', BLUE)] };

#[doc = "A stamp one cell to a pixel, standing on the floor."]
const ORIGIN: Origin = Origin { across: 0.0, high: 0.0, size: 1.0 };

fn near(first: f32, second: f32) -> bool {
    (first - second).abs() < 1e-4
}

fn same(first: [f32; 4], second: [f32; 4]) -> bool {
    first.iter().zip(second.iter()).all(|(one, other)| near(*one, *other))
}

#[test]
fn a_run_of_one_colour_is_one_box() {
    let spots = spots_of(&ART, ORIGIN);
    assert_eq!(spots.len(), 4, "rr, r, bb and b: four runs");
}

#[test]
fn a_gap_in_the_picture_draws_nothing() {
    let covered: f32 = spots_of(&ART, ORIGIN).iter().map(|spot| spot.wide * spot.tall).sum();
    assert!(near(covered, 6.0), "six lit pixels, covered {covered}");
}

#[test]
fn the_first_row_of_the_picture_sits_on_top() {
    let spots = spots_of(&ART, ORIGIN);
    let top = spots.iter().map(|spot| spot.high).fold(0.0, f32::max);
    assert!(near(top, 2.0), "the top row of three sits two cells up, was {top}");
}

#[test]
fn a_run_is_as_wide_as_its_pixels() {
    let spots = spots_of(&ART, ORIGIN);
    assert!(spots.iter().any(|spot| near(spot.wide, 2.0)), "a run of two is two wide");
}

#[test]
fn the_size_scales_every_box() {
    let small = spots_of(&ART, Origin { size: 0.5, ..ORIGIN });
    assert!(small.iter().all(|spot| near(spot.tall, 0.5)), "each box is half a cell tall");
}

#[test]
fn a_pixel_takes_the_colour_its_letter_names() {
    let spots = spots_of(&ART, ORIGIN);
    assert!(spots.iter().any(|spot| same(spot.tint, BLUE)), "blue is drawn");
    assert!(
        spots.iter().all(|spot| same(spot.tint, BLUE) || same(spot.tint, RED)),
        "nothing else is"
    );
}

#[test]
fn a_letter_with_no_colour_draws_nothing() {
    let art = Art { rows: &["xx"], palette: &[] };
    assert!(spots_of(&art, ORIGIN).is_empty(), "no palette, no boxes");
}

#[test]
fn the_picture_stands_where_the_origin_puts_it() {
    let spots = spots_of(&ART, Origin { across: 3.0, high: 4.0, size: 1.0 });
    assert!(spots.iter().all(|spot| spot.across >= 3.0 && spot.high >= 4.0), "nothing left of it");
}
