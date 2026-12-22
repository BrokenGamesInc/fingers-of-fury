#![doc = "The byte one key code stands for under one keyboard layout."]

use crate::dvorak::dvorak_at;
use crate::qwerty::qwerty_at;
use miniquad::KeyCode;

#[doc = "The physical key code one key stands for, as the count the API holds."]
#[expect(clippy::as_conversions, reason = "KeyCode is repr(u16) with no cast-free way")]
#[must_use]
const fn code_of(code: KeyCode) -> u16 {
    code as u16
}

#[doc = "The byte one key code stands for on the QWERTY layout, or None off the letters."]
#[must_use]
pub(crate) fn qwerty_of(code: KeyCode) -> Option<u8> {
    qwerty_at(code_of(code))
}

#[doc = "The byte one key code stands for on the Dvorak layout, or None off the letters."]
#[must_use]
pub(crate) const fn dvorak_of(code: KeyCode) -> Option<u8> {
    dvorak_at(code_of(code))
}

#[doc = "The byte one key code stands for under one layout, or None off the letters."]
#[must_use]
pub(crate) fn byte_of(code: KeyCode, dvorak: bool) -> Option<u8> {
    if dvorak { dvorak_of(code) } else { qwerty_of(code) }
}
