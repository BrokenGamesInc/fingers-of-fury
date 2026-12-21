#![doc = "The byte one key code stands for, in the range a lesson key holds."]

use miniquad::KeyCode;

#[doc = "The byte one key code stands for, or None for a key the lesson never names."]
#[doc = "A key code is a u16, so one above the byte range names no lesson key."]
#[must_use]
pub(crate) const fn byte_of(code: KeyCode) -> Option<u8> {
    match code {
        KeyCode::A | KeyCode::S | KeyCode::D | KeyCode::F => Some(home_low(code)),
        KeyCode::G | KeyCode::H | KeyCode::J | KeyCode::K => Some(home_high(code)),
        KeyCode::L | KeyCode::Q | KeyCode::W | KeyCode::E => Some(top_first(code)),
        _ => home_last(code),
    }
}

#[doc = "The byte of the keys the first match leaves out."]
#[must_use]
const fn home_last(code: KeyCode) -> Option<u8> {
    match code {
        KeyCode::R | KeyCode::T | KeyCode::Y | KeyCode::U => Some(top_last(code)),
        KeyCode::I | KeyCode::O | KeyCode::P | KeyCode::Z => Some(bottom_first(code)),
        KeyCode::X | KeyCode::C | KeyCode::V | KeyCode::B => Some(bottom_last(code)),
        KeyCode::N | KeyCode::M => Some(bottom_two(code)),
        _ => None,
    }
}

#[doc = "The byte of the home row keys the first match leaves out."]
#[must_use]
const fn home_low(code: KeyCode) -> u8 {
    match code {
        KeyCode::A => 0x61,
        KeyCode::S => 0x73,
        KeyCode::D => 0x64,
        _ => 0x66,
    }
}

#[doc = "The byte of the home row keys the second match leaves out."]
#[must_use]
const fn home_high(code: KeyCode) -> u8 {
    match code {
        KeyCode::G => 0x67,
        KeyCode::H => 0x68,
        KeyCode::J => 0x6a,
        _ => 0x6b,
    }
}

#[doc = "The byte of the top row keys the first match leaves out."]
#[must_use]
const fn top_first(code: KeyCode) -> u8 {
    match code {
        KeyCode::L => 0x6c,
        KeyCode::Q => 0x71,
        KeyCode::W => 0x77,
        _ => 0x65,
    }
}

#[doc = "The byte of the top row keys the second match leaves out."]
#[must_use]
const fn top_last(code: KeyCode) -> u8 {
    match code {
        KeyCode::R => 0x72,
        KeyCode::T => 0x74,
        KeyCode::Y => 0x79,
        _ => 0x75,
    }
}

#[doc = "The byte of the bottom row keys the first match leaves out."]
#[must_use]
const fn bottom_first(code: KeyCode) -> u8 {
    match code {
        KeyCode::I => 0x69,
        KeyCode::O => 0x6f,
        KeyCode::P => 0x70,
        _ => 0x7a,
    }
}

#[doc = "The byte of the bottom row keys the second match leaves out."]
#[must_use]
const fn bottom_last(code: KeyCode) -> u8 {
    match code {
        KeyCode::X => 0x78,
        KeyCode::C => 0x63,
        KeyCode::V => 0x76,
        _ => 0x62,
    }
}

#[doc = "The byte of the last two bottom row keys."]
#[must_use]
const fn bottom_two(code: KeyCode) -> u8 {
    match code {
        KeyCode::N => 0x6e,
        _ => 0x6d,
    }
}
