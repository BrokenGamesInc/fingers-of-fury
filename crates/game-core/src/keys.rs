use crate::{Finger, Key, LessonId};

#[doc = "The home row keys, in the order a player meets them."]
pub const HOME_KEYS: [Key; 7] = [Key::F, Key::J, Key::D, Key::K, Key::S, Key::L, Key::A];

#[doc = "The top row keys, in the order a player meets them."]
pub const TOP_KEYS: [Key; 10] =
    [Key::Q, Key::W, Key::E, Key::R, Key::T, Key::Y, Key::U, Key::I, Key::O, Key::P];

#[doc = "The bottom row keys, in the order a player meets them."]
pub const BOTTOM_KEYS: [Key; 7] = [Key::Z, Key::X, Key::C, Key::V, Key::B, Key::N, Key::M];

#[doc = "The home keys padded to ten slots with the rest position."]
const PADDED: [Key; 10] =
    [Key::F, Key::J, Key::D, Key::K, Key::S, Key::L, Key::A, Key::A, Key::A, Key::A];

#[doc = "The keys of the home row lesson."]
#[must_use]
pub const fn keys_of_home() -> [Key; 7] {
    HOME_KEYS
}

#[doc = "The keys of the top row lesson."]
#[must_use]
pub const fn keys_of_top() -> [Key; 10] {
    TOP_KEYS
}

#[doc = "The keys of the bottom row lesson."]
#[must_use]
pub const fn keys_of_bottom() -> [Key; 7] {
    BOTTOM_KEYS
}

#[doc = "The home keys, padded out to the width of the widest lesson."]
#[must_use]
pub(crate) const fn padded_home() -> [Key; 10] {
    PADDED
}

#[doc = "The number of steps one lesson teaches, which is the number of keys on its row."]
#[must_use]
pub const fn steps_of(id: LessonId) -> usize {
    match id {
        LessonId::HomeKeys => keys_of_home().len(),
        LessonId::TopRow => keys_of_top().len(),
        LessonId::Last => keys_of_bottom().len(),
    }
}

#[doc = "True when a key belongs to the row one lesson teaches."]
#[must_use]
pub fn row_has(id: LessonId, key: Key) -> bool {
    keys_of(id).contains(&key)
}

#[doc = "The keys of a lesson."]
#[must_use]
pub const fn keys_of(id: LessonId) -> [Key; 10] {
    match id {
        LessonId::HomeKeys => padded_home(),
        LessonId::TopRow => TOP_KEYS,
        LessonId::Last => padded_bottom(),
    }
}

#[doc = "The bottom keys, padded out to the width of the widest lesson."]
#[must_use]
pub(crate) const fn padded_bottom() -> [Key; 10] {
    [Key::Z, Key::X, Key::C, Key::V, Key::B, Key::N, Key::M, Key::M, Key::M, Key::M]
}

#[doc = "The finger that reaches a key."]
#[must_use]
pub const fn finger_of(key: Key) -> Finger {
    match key {
        Key::A | Key::Q | Key::Z => Finger::LeftPinky,
        Key::S | Key::W | Key::X => Finger::LeftRing,
        Key::D | Key::E | Key::C => Finger::LeftMiddle,
        Key::V | Key::B => Finger::LeftIndex,
        _ => finger_of_rest(key),
    }
}

#[doc = "The finger that reaches one of the keys the first match leaves out."]
const fn finger_of_rest(key: Key) -> Finger {
    match key {
        Key::F | Key::R | Key::T => Finger::LeftIndex,
        Key::J | Key::Y | Key::U | Key::N => Finger::RightIndex,
        Key::K | Key::I | Key::M => Finger::RightMiddle,
        Key::L | Key::O => Finger::RightRing,
        _ => Finger::RightPinky,
    }
}
