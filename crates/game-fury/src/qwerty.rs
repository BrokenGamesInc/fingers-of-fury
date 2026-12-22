#![doc = "The letter one physical key code stands for on the QWERTY layout."]

#[doc = "The bytes of the letters of the alphabet, in the order the tables read them."]
const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyz";

#[doc = "The place one letter of the alphabet sits in the tables, split so each arm stays short."]
#[must_use]
const fn place_of(first: u16) -> usize {
    let held = first.wrapping_sub(0x41);
    match held {
        0..=12 => low_of(held),
        13..=25 => high_of(held),
        _ => 0,
    }
}

#[doc = "The place of the letters from a to m in the tables."]
#[must_use]
const fn low_of(held: u16) -> usize {
    if held <= 5 { low_first(held) } else { low_last(held) }
}

#[doc = "The place of the first half of the letters from a to m."]
#[must_use]
const fn low_first(held: u16) -> usize {
    match held {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        _ => 5,
    }
}

#[doc = "The place of the last half of the letters from a to m."]
#[must_use]
const fn low_last(held: u16) -> usize {
    match held {
        6 => 6,
        7 => 7,
        8 => 8,
        9 => 9,
        10 => 10,
        _ => low_last_last(held),
    }
}

#[doc = "The place of the last two letters from a to m."]
#[must_use]
const fn low_last_last(held: u16) -> usize {
    match held {
        11 => 11,
        _ => 12,
    }
}

#[doc = "The place of the letters from n to z in the tables."]
#[must_use]
const fn high_of(held: u16) -> usize {
    if held <= 18 { high_first(held) } else { high_last(held) }
}

#[doc = "The place of the first half of the letters from n to z."]
#[must_use]
const fn high_first(held: u16) -> usize {
    match held {
        13 => 13,
        14 => 14,
        15 => 15,
        16 => 16,
        17 => 17,
        _ => 18,
    }
}

#[doc = "The place of the last half of the letters from n to z."]
#[must_use]
const fn high_last(held: u16) -> usize {
    match held {
        19 => 19,
        20 => 20,
        21 => 21,
        22 => 22,
        23 => 23,
        _ => high_last_last(held),
    }
}

#[doc = "The place of the last two letters from n to z."]
#[must_use]
const fn high_last_last(held: u16) -> usize {
    match held {
        24 => 24,
        _ => 25,
    }
}

#[doc = "The letter one physical key code stands for on the QWERTY layout, or None off its letters."]
#[must_use]
pub(crate) fn qwerty_at(first: u16) -> Option<u8> {
    if !letter_code(first) {
        return None;
    }
    LETTERS.get(place_of(first)).copied()
}

#[doc = "True while one physical key code names a letter of the alphabet."]
#[must_use]
const fn letter_code(first: u16) -> bool {
    first >= 0x41 && first <= 0x5a
}
