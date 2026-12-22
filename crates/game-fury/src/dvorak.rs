#![doc = "The letter one physical key code stands for on the Dvorak layout."]

#[doc = "The letter the Dvorak layout puts under one physical key code, split so each arm stays short."]
#[must_use]
const fn under_of(first: u16) -> u8 {
    match first {
        0x0051..=0x0059 => under_low(first),
        0x0041..=0x004e => under_high(first),
        _ => under_late(first),
    }
}

#[doc = "The letter the Dvorak layout puts under the physical key codes of the first block."]
#[must_use]
const fn under_low(first: u16) -> u8 {
    match first {
        0x0051 => b'y',
        0x0057 => b'c',
        0x0045 => b'r',
        0x0052 => b'p',
        0x0054 => b'f',
        _ => under_low_last(first),
    }
}

#[doc = "The letter the Dvorak layout puts under the sixth code of the first block."]
#[must_use]
const fn under_low_last(first: u16) -> u8 {
    match first {
        0x0059 => b'g',
        _ => under_low_last_last(first),
    }
}

#[doc = "The letter the Dvorak layout puts under the last two codes of the first block."]
#[must_use]
const fn under_low_last_last(first: u16) -> u8 {
    match first {
        0x0055 => b'd',
        _ => under_low_late(first),
    }
}

#[doc = "The letter the Dvorak layout puts under the last code of the first block."]
#[must_use]
const fn under_low_late(first: u16) -> u8 {
    match first {
        0x0049 => b'h',
        _ => under_last(first),
    }
}

#[doc = "The letter the Dvorak layout puts under the physical key codes of the last block."]
#[must_use]
const fn under_last(first: u16) -> u8 {
    match first {
        0x004f => b't',
        0x0050 => b'x',
        0x0041 => b'a',
        0x0053 => b'o',
        _ => under_last_last(first),
    }
}

#[doc = "The letter the Dvorak layout puts under the last two codes of the last block."]
#[must_use]
const fn under_last_last(first: u16) -> u8 {
    match first {
        0x0044 => b'e',
        0x0046 => b'u',
        _ => b'w',
    }
}

#[doc = "The letter the Dvorak layout puts under the physical key codes of the second block."]
#[must_use]
const fn under_high(first: u16) -> u8 {
    match first {
        0x0047 => b'i',
        0x0048 => b'q',
        0x004a => b'n',
        0x004b => b's',
        0x004c => b'z',
        _ => under_high_last(first),
    }
}

#[doc = "The letter the Dvorak layout puts under the last two codes of the second block."]
#[must_use]
const fn under_high_last(first: u16) -> u8 {
    match first {
        0x005a => b'j',
        0x0058 => b'k',
        0x0043 => b'b',
        _ => under_late(first),
    }
}

#[doc = "The letter the Dvorak layout puts under the rest of its physical key codes."]
#[must_use]
const fn under_late(first: u16) -> u8 {
    match first {
        0x0056 => b'm',
        0x0042 => b'v',
        0x004e => b'l',
        _ => b'w',
    }
}

#[doc = "True while one physical key code names a letter of the alphabet."]
#[must_use]
const fn letter_code(first: u16) -> bool {
    first >= 0x41 && first <= 0x5a
}

#[doc = "The letter one physical key code stands for on the Dvorak layout, or None off its letters."]
#[must_use]
pub(crate) const fn dvorak_at(first: u16) -> Option<u8> {
    if letter_code(first) { Some(under_of(first)) } else { None }
}
