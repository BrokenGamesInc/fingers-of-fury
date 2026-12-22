#![doc = "The name and the colour of each finger."]

use crate::colours::{FINGERS, INK};
use game_core::Finger;

#[doc = "The eight fingers with their names, left little finger first."]
const ALL: [(Finger, &str); 8] = [
    (Finger::LeftPinky, "LEFT PINKY"),
    (Finger::LeftRing, "LEFT RING"),
    (Finger::LeftMiddle, "LEFT MIDDLE"),
    (Finger::LeftIndex, "LEFT INDEX"),
    (Finger::RightIndex, "RIGHT INDEX"),
    (Finger::RightMiddle, "RIGHT MIDDLE"),
    (Finger::RightRing, "RIGHT RING"),
    (Finger::RightPinky, "RIGHT PINKY"),
];

#[doc = "The name of one finger, as the text a page draws."]
#[must_use]
pub(crate) fn name_of(finger: Finger) -> &'static str {
    ALL.iter().find(|(held, _)| *held == finger).map_or("", |(_, name)| *name)
}

#[doc = "The colour one finger is drawn in."]
#[must_use]
pub(crate) fn tint_of(finger: Finger) -> [f32; 4] {
    let at = ALL.iter().position(|(held, _)| *held == finger);
    at.and_then(|place| FINGERS.get(place)).copied().unwrap_or(INK)
}
