use crate::{Finger, Key, LessonId};

#[doc = "The home row keys, in the order a player meets them."]
pub const HOME_KEYS: [Key; 9] =
    [Key::F, Key::J, Key::D, Key::K, Key::S, Key::L, Key::A, Key::G, Key::H];

#[doc = "The top row keys, in the order a player meets them."]
pub const TOP_KEYS: [Key; 10] =
    [Key::Q, Key::W, Key::E, Key::R, Key::T, Key::Y, Key::U, Key::I, Key::O, Key::P];

#[doc = "The bottom row keys, in the order a player meets them."]
pub const BOTTOM_KEYS: [Key; 7] = [Key::Z, Key::X, Key::C, Key::V, Key::B, Key::N, Key::M];

#[doc = "The keys of the home row lesson."]
#[must_use]
pub const fn keys_of_home() -> [Key; 9] {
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

#[doc = "The number of steps one lesson teaches, which is the number of keys on its row."]
#[must_use]
pub const fn steps_of(id: LessonId) -> usize {
    match id {
        LessonId::HomeKeys => keys_of_home().len(),
        LessonId::TopRow => keys_of_top().len(),
        LessonId::Last => keys_of_bottom().len(),
    }
}

#[doc = "The key that steps the paddle left on one row: a left-of-middle key of that row."]
#[must_use]
pub const fn steer_left(id: LessonId) -> Key {
    match id {
        LessonId::HomeKeys => Key::F,
        LessonId::TopRow => Key::Q,
        LessonId::Last => Key::Z,
    }
}

#[doc = "The key that steps the paddle right on one row: a right-of-middle key of that row."]
#[must_use]
pub const fn steer_right(id: LessonId) -> Key {
    match id {
        LessonId::HomeKeys => Key::J,
        LessonId::TopRow => Key::Y,
        LessonId::Last => Key::B,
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
    keys_of_row(id)
}

#[doc = "The keys of one row, in the order a player meets them and padded out to the widest row."]
#[must_use]
pub const fn row_keys(id: LessonId) -> [Key; 10] {
    keys_of_row(id)
}

#[doc = "The keys of a lesson's own row, padded out to the widest row."]
#[must_use]
const fn keys_of_row(id: LessonId) -> [Key; 10] {
    match id {
        LessonId::Last => padded(BOTTOM_KEYS),
        LessonId::TopRow => TOP_KEYS,
        LessonId::HomeKeys => padded_home(HOME_KEYS),
    }
}

#[doc = "The keys of the home row, padded out to the width of the widest row."]
#[must_use]
const fn padded_home(keys: [Key; 9]) -> [Key; 10] {
    [keys[0], keys[1], keys[2], keys[3], keys[4], keys[5], keys[6], keys[7], keys[8], keys[8]]
}

#[doc = "The keys of a row, padded out to the width of the widest row."]
#[must_use]
const fn padded(keys: [Key; 7]) -> [Key; 10] {
    [keys[0], keys[1], keys[2], keys[3], keys[4], keys[5], keys[6], keys[6], keys[6], keys[6]]
}

#[doc = "True when a key belongs to the row one lesson teaches."]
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
        Key::F | Key::R | Key::T | Key::G => Finger::LeftIndex,
        Key::J | Key::Y | Key::U | Key::N | Key::H => Finger::RightIndex,
        Key::K | Key::I | Key::M => Finger::RightMiddle,
        Key::L | Key::O => Finger::RightRing,
        _ => Finger::RightPinky,
    }
}
