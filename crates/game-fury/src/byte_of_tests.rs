#![doc = "Tests for the byte one key code stands for."]

use crate::byte_of::{byte_of, dvorak_of, qwerty_of};
use game_core::key_of_byte;
use miniquad::KeyCode;

#[test]
fn a_lesson_key_names_the_byte_the_lesson_reads() {
    assert_eq!(byte_of(KeyCode::F, false), Some(0x66), "F stands for the byte of f");
    assert_eq!(byte_of(KeyCode::J, false), Some(0x6a), "J stands for the byte of j");
    assert_eq!(byte_of(KeyCode::A, false), Some(0x61), "A stands for the byte of a");
}

#[test]
fn every_key_the_lessons_name_maps_to_its_own_byte() {
    for (code, byte) in [
        (KeyCode::A, 0x61),
        (KeyCode::S, 0x73),
        (KeyCode::D, 0x64),
        (KeyCode::F, 0x66),
        (KeyCode::G, 0x67),
        (KeyCode::H, 0x68),
        (KeyCode::J, 0x6a),
        (KeyCode::K, 0x6b),
        (KeyCode::L, 0x6c),
    ] {
        assert_eq!(byte_of(code, false), Some(byte), "{code:?} stands for {byte:#x}");
    }
}

#[test]
fn every_key_the_lessons_name_maps_to_its_own_byte_on_the_top_row() {
    for (code, byte) in [
        (KeyCode::Q, 0x71),
        (KeyCode::W, 0x77),
        (KeyCode::E, 0x65),
        (KeyCode::R, 0x72),
        (KeyCode::T, 0x74),
        (KeyCode::Y, 0x79),
        (KeyCode::U, 0x75),
        (KeyCode::I, 0x69),
        (KeyCode::O, 0x6f),
        (KeyCode::P, 0x70),
    ] {
        assert_eq!(byte_of(code, false), Some(byte), "{code:?} stands for {byte:#x}");
    }
}

#[test]
fn every_key_the_lessons_name_maps_to_its_own_byte_on_the_last_row() {
    for (code, byte) in [
        (KeyCode::Z, 0x7a),
        (KeyCode::X, 0x78),
        (KeyCode::C, 0x63),
        (KeyCode::V, 0x76),
        (KeyCode::B, 0x62),
        (KeyCode::N, 0x6e),
        (KeyCode::M, 0x6d),
    ] {
        assert_eq!(byte_of(code, false), Some(byte), "{code:?} stands for {byte:#x}");
    }
}

#[test]
fn a_key_the_lessons_never_name_stands_for_no_byte() {
    assert_eq!(byte_of(KeyCode::Escape, false), None, "Escape names no lesson key");
    assert_eq!(byte_of(KeyCode::Enter, false), None, "Enter names no lesson key");
    assert_eq!(byte_of(KeyCode::Space, false), None, "Space names no lesson key");
}

#[test]
fn every_byte_a_key_code_names_is_a_byte_a_lesson_can_read() {
    for code in [KeyCode::A, KeyCode::F, KeyCode::Q, KeyCode::Z, KeyCode::M] {
        let byte = byte_of(code, false).unwrap_or(0);
        assert!(key_of_byte(byte).is_some(), "{code:?} names a byte a lesson reads");
    }
}

#[test]
fn the_qwerty_layout_reads_a_key_code_as_its_own_letter() {
    assert_eq!(qwerty_of(KeyCode::Q), Some(b'q'), "Q stands for q on QWERTY");
    assert_eq!(qwerty_of(KeyCode::P), Some(b'p'), "P stands for p on QWERTY");
}

#[test]
fn the_dvorak_layout_reads_a_key_code_as_the_letter_under_it() {
    assert_eq!(dvorak_of(KeyCode::Q), Some(b'y'), "the key under Q spells y on Dvorak");
    assert_eq!(dvorak_of(KeyCode::W), Some(b'c'), "the key under W spells c on Dvorak");
    assert_eq!(dvorak_of(KeyCode::B), Some(b'v'), "the key under B spells v on Dvorak");
}

#[test]
fn the_dvorak_layout_leaves_a_key_code_off_the_letters_alone() {
    assert_eq!(dvorak_of(KeyCode::Escape), None, "Escape names no letter on Dvorak");
    assert_eq!(dvorak_of(KeyCode::Enter), None, "Enter names no letter on Dvorak");
}

#[test]
fn one_layout_stands_for_a_key_code_and_the_other_does_not() {
    assert_eq!(byte_of(KeyCode::W, true), Some(b'c'), "W spells c on Dvorak");
    assert_eq!(byte_of(KeyCode::W, false), Some(b'w'), "W spells w on QWERTY");
}

#[test]
fn every_dvorak_byte_is_a_byte_a_lesson_can_read() {
    for code in [KeyCode::D, KeyCode::H, KeyCode::T, KeyCode::Y, KeyCode::Z] {
        let byte = byte_of(code, true).unwrap_or(0);
        assert!(key_of_byte(byte).is_some(), "{code:?} names a byte a lesson reads on Dvorak");
    }
}
