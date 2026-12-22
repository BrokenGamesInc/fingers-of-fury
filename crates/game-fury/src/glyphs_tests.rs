#![doc = "Tests for the bitmap font the front end draws text in."]

use crate::font::{TALL, lit_at, order_of, rows_of};
use crate::glyphs::{COUNT, GLYPHS, ORDER};

#[test]
fn the_font_holds_one_row_of_five_bits_for_every_letter_it_names() {
    for rows in GLYPHS {
        assert_eq!(rows.len(), TALL, "every letter holds seven rows");
        for byte in rows {
            assert!(byte <= 0b0001_1111, "a row holds at most five pixels, saw {byte:b}");
        }
    }
}

#[test]
fn the_font_holds_every_letter_and_digit_it_names() {
    assert_eq!(GLYPHS.len(), ORDER.len(), "the font holds one row set per letter it names");
    assert_eq!(COUNT, ORDER.len(), "the count names every letter the font holds");
}

#[test]
fn a_letter_is_drawn_from_the_rows_its_bitmaps_hold() {
    assert_eq!(rows_of(b'A'), GLYPHS[0], "A draws from the font's first rows");
}

#[test]
fn a_digit_is_drawn_from_the_rows_its_bitmaps_hold() {
    let at = ORDER.iter().position(|byte| *byte == b'3').unwrap_or(0);
    assert_eq!(rows_of(b'3')[0], GLYPHS[at][0], "3 draws from the font's own rows");
}

#[test]
fn a_byte_the_font_holds_no_row_for_draws_nothing() {
    assert_eq!(rows_of(b' '), [0; TALL], "a space lights no pixel");
    assert_eq!(rows_of(b'#'), [0; TALL], "a byte the font lacks lights nothing");
}

#[test]
fn every_letter_the_font_names_lights_something() {
    for byte in ORDER {
        assert!(rows_of(byte).iter().any(|row| *row != 0), "{byte} lights a pixel");
    }
}

#[test]
fn no_two_letters_share_the_same_rows() {
    let mut seen: Vec<[u8; TALL]> = Vec::new();
    for byte in ORDER {
        let rows = rows_of(byte);
        assert!(!seen.contains(&rows), "the {byte} letter is drawn twice");
        seen.push(rows);
    }
}

#[test]
fn a_byte_past_the_fonts_last_has_no_index() {
    assert_eq!(order_of(b'#'), COUNT, "a byte the font lacks is past its last");
}

#[test]
fn a_lit_pixel_is_one_the_row_of_its_letter_sets() {
    let rows = rows_of(b'A');
    assert!(lit_at(rows, 1), "the top row of A lights its second pixel");
    assert!(!lit_at(rows, 0), "the top row of A leaves its first pixel dark");
}

#[test]
fn the_marks_a_page_draws_are_in_the_font() {
    for byte in *b"/-:.!?>" {
        assert!(order_of(byte) < COUNT, "the mark {} is in the font", char::from(byte));
    }
}
