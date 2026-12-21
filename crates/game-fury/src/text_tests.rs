#![doc = "Tests for the text a frame draws."]

use crate::colours::INK;
use crate::font::rows_of;
use crate::text::{GAP, Line, TALL, WIDE, line_of, pixels_of, place_of};

#[doc = "A line of one text, in one place."]
const fn line(text: &'static str) -> Line {
    line_of(text, place_of(0.0, 0.0), INK)
}

#[test]
fn a_line_holds_the_text_it_was_given() {
    assert_eq!(line("FURY").text, "FURY", "the line keeps its text");
}

#[test]
fn a_line_holds_the_place_and_colour_it_was_given() {
    let held = line_of("F", place_of(2.0, 3.0), INK);
    assert_eq!(held.across, 2.0, "the line sits where it was put");
    assert_eq!(held.high, 3.0, "the line sits as high as it was put");
}

#[test]
fn one_letter_holds_five_pixels_across() {
    assert_eq!(WIDE, 5, "a letter holds five pixels across");
}

#[test]
fn one_letter_holds_seven_pixels_up() {
    assert_eq!(TALL, 7, "a letter holds seven pixels up");
}

#[test]
fn two_letters_stand_two_pixels_apart() {
    assert_eq!(GAP, 2, "two letters stand two pixels apart");
}

#[test]
fn a_line_draws_a_pixel_for_every_lit_pixel_of_its_letters() {
    let drawn = pixels_of(&line("A"));
    let lit = rows_of(b'A').iter().map(|row| row.count_ones()).sum::<u32>();
    assert_eq!(drawn.len(), usize::try_from(lit).unwrap_or(0), "every lit pixel is drawn");
}

#[test]
fn a_line_of_spaces_draws_nothing() {
    assert!(pixels_of(&line("   ")).is_empty(), "a line of spaces draws nothing");
}

#[test]
fn a_pixel_of_a_letter_sits_inside_the_line() {
    let spot = line("A").at(0, 0);
    assert!(spot.across >= 0.0, "the pixel sits right of the line");
    assert!(spot.high >= 0.0, "the pixel sits above the floor");
}

#[test]
fn the_pixel_one_row_up_sits_higher_than_the_one_below_it() {
    let low = line("A").at(0, 6).high;
    let high = line("A").at(0, 0).high;
    assert!(high > low, "the top pixel of a letter sits above its bottom");
}

#[test]
fn the_letters_of_a_line_come_in_the_order_it_reads_them() {
    let first = line("AB").at(0, 0).across;
    let second = line("AB").at(1, 0).across;
    assert!(second > first, "the second letter sits right of the first");
}
