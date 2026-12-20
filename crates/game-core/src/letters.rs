#![doc = "The letter each key prints, and the key each byte stands for."]
use crate::Key;

#[doc = "The letter a key prints."]
#[must_use]
pub const fn letter_of(key: Key) -> char {
    match key {
        Key::Q => 'q',
        Key::W => 'w',
        Key::E => 'e',
        Key::R => 'r',
        _ => letter_of_tail(key),
    }
}

#[doc = "The letter a key of the second block of the list prints."]
#[must_use]
const fn letter_of_tail(key: Key) -> char {
    match key {
        Key::T => 't',
        Key::Y => 'y',
        Key::U => 'u',
        Key::I => 'i',
        _ => letter_of_last(key),
    }
}

#[doc = "The letter a key of the last block of the list prints."]
#[must_use]
const fn letter_of_last(key: Key) -> char {
    match key {
        Key::O => 'o',
        Key::P => 'p',
        _ => letter_of_home(key),
    }
}

#[doc = "The letter a home row key prints."]
#[must_use]
const fn letter_of_home(key: Key) -> char {
    match key {
        Key::A => 'a',
        Key::S => 's',
        Key::D => 'd',
        Key::F => 'f',
        _ => letter_of_home_tail(key),
    }
}

#[doc = "The letter the middle home row keys print."]
#[must_use]
const fn letter_of_home_tail(key: Key) -> char {
    match key {
        Key::G => 'g',
        Key::H => 'h',
        Key::J => 'j',
        _ => letter_of_home_last(key),
    }
}

#[doc = "The letter the last home row keys print."]
#[must_use]
const fn letter_of_home_last(key: Key) -> char {
    match key {
        Key::K => 'k',
        _ => letter_of_bottom(key),
    }
}

#[doc = "The letter a bottom row key prints, or the last home row letter."]
#[must_use]
const fn letter_of_bottom(key: Key) -> char {
    match key {
        Key::Z => 'z',
        Key::X => 'x',
        Key::C => 'c',
        Key::V => 'v',
        _ => letter_of_bottom_tail(key),
    }
}

#[doc = "The letter one of the later bottom row keys prints."]
#[must_use]
const fn letter_of_bottom_tail(key: Key) -> char {
    match key {
        Key::B => 'b',
        Key::N => 'n',
        Key::M => 'm',
        _ => 'l',
    }
}

#[doc = "The key a home row byte stands for, ignoring case."]
#[must_use]
const fn key_of_home_byte(byte: u8) -> Option<Key> {
    match byte | 0x20 {
        b'a' => Some(Key::A),
        b's' => Some(Key::S),
        b'd' => Some(Key::D),
        b'f' => Some(Key::F),
        _ => key_of_home_tail(byte),
    }
}

#[doc = "The key the middle home row bytes stand for."]
#[must_use]
const fn key_of_home_tail(byte: u8) -> Option<Key> {
    match byte | 0x20 {
        b'g' => Some(Key::G),
        b'h' => Some(Key::H),
        b'j' => Some(Key::J),
        _ => key_of_home_last(byte),
    }
}

#[doc = "The key the last home row bytes stand for."]
#[must_use]
const fn key_of_home_last(byte: u8) -> Option<Key> {
    match byte | 0x20 {
        b'k' => Some(Key::K),
        b'l' => Some(Key::L),
        _ => None,
    }
}

#[doc = "The key a top row byte stands for, ignoring case."]
#[must_use]
const fn key_of_top_byte(byte: u8) -> Option<Key> {
    match byte | 0x20 {
        b'q' => Some(Key::Q),
        b'w' => Some(Key::W),
        b'e' => Some(Key::E),
        b'r' => Some(Key::R),
        _ => key_of_top_tail(byte),
    }
}

#[doc = "The key a byte of the last block of the top row stands for."]
#[must_use]
const fn key_of_top_tail(byte: u8) -> Option<Key> {
    match byte | 0x20 {
        b't' => Some(Key::T),
        b'y' => Some(Key::Y),
        b'u' => Some(Key::U),
        b'i' => Some(Key::I),
        _ => key_of_top_last(byte),
    }
}

#[doc = "The key the P byte stands for."]
#[must_use]
const fn key_of_top_last(byte: u8) -> Option<Key> {
    match byte | 0x20 {
        b'o' => Some(Key::O),
        b'p' => Some(Key::P),
        _ => None,
    }
}

#[doc = "The key a bottom row byte stands for, ignoring case."]
#[must_use]
const fn key_of_bottom_byte(byte: u8) -> Option<Key> {
    match byte | 0x20 {
        b'z' => Some(Key::Z),
        b'x' => Some(Key::X),
        b'c' => Some(Key::C),
        b'v' => Some(Key::V),
        b'b' => Some(Key::B),
        _ => key_of_bottom_tail(byte),
    }
}

#[doc = "The key the last two bottom row bytes stand for."]
#[must_use]
const fn key_of_bottom_tail(byte: u8) -> Option<Key> {
    match byte | 0x20 {
        b'n' => Some(Key::N),
        b'm' => Some(Key::M),
        _ => None,
    }
}

#[doc = "The key a byte stands for, ignoring case."]
#[must_use]
pub const fn key_of_byte(byte: u8) -> Option<Key> {
    match key_of_home_byte(byte) {
        Some(key) => Some(key),
        None => match key_of_top_byte(byte) {
            Some(key) => Some(key),
            None => key_of_bottom_byte(byte),
        },
    }
}
