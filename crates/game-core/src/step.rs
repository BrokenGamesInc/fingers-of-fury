use crate::keys::{keys_of_bottom, keys_of_home, keys_of_top, steps_of};
use crate::{Key, LessonId};

#[doc = "The lesson a saved name stands for, or the first one when the name is unknown."]
#[must_use]
pub fn lesson_of(text: &str) -> LessonId {
    match text {
        "TopRow" => LessonId::TopRow,
        "Last" => LessonId::Last,
        _ => LessonId::HomeKeys,
    }
}

#[doc = "The name a lesson saves under."]
#[must_use]
pub const fn name_of(lesson: LessonId) -> &'static str {
    match lesson {
        LessonId::HomeKeys => "HomeKeys",
        LessonId::TopRow => "TopRow",
        LessonId::Last => "Last",
    }
}

#[doc = "The keys the steps up to `step` teach, rest position skipped."]
#[must_use]
pub fn learned(step: usize) -> Vec<Key> {
    learned_on(LessonId::HomeKeys, step)
}

#[doc = "The keys the steps up to `step` teach on one row, rest position skipped."]
#[must_use]
pub fn learned_on(id: LessonId, step: usize) -> Vec<Key> {
    let mut keys = Vec::new();
    let mut index = 1;
    while index <= step && index <= steps_of(id) {
        keys.push(row_step_key(id, index));
        index += 1;
    }
    keys
}

#[doc = "The key one step of the home row lesson teaches, in the order a player meets them."]
#[must_use]
pub const fn step_key(step: usize) -> Key {
    let keys = keys_of_home();
    if step < keys.len() { home_key_at(step) } else { Key::H }
}

#[doc = "The key one step of the top row lesson teaches, in the order a player meets them."]
#[must_use]
pub const fn top_step_key(step: usize) -> Key {
    let keys = keys_of_top();
    if step < keys.len() { top_key_at(step) } else { Key::Y }
}

#[doc = "The top row key one step teaches, taken by position."]
const fn top_key_at(step: usize) -> Key {
    match step {
        1 => Key::R,
        2 => Key::U,
        3 => Key::E,
        4 => Key::I,
        5 => Key::W,
        _ => top_key_late(step),
    }
}

#[doc = "The top row key one of the later steps teaches."]
const fn top_key_late(step: usize) -> Key {
    match step {
        6 => Key::O,
        7 => Key::Q,
        8 => Key::P,
        9 => Key::T,
        _ => Key::Y,
    }
}

#[doc = "The key one step of a lesson teaches, in the order a player meets them."]
#[must_use]
pub const fn row_step_key(id: LessonId, step: usize) -> Key {
    match id {
        LessonId::Last => bottom_step_key(step),
        LessonId::TopRow => top_step_key(step),
        LessonId::HomeKeys => step_key(step),
    }
}

#[doc = "The key one step of the bottom row lesson teaches, in the order a player meets them."]
#[must_use]
pub const fn bottom_step_key(step: usize) -> Key {
    let keys = keys_of_bottom();
    if step < keys.len() { bottom_key_at(step) } else { Key::Z }
}

#[doc = "The bottom row key one step teaches, taken by position."]
const fn bottom_key_at(step: usize) -> Key {
    match step {
        1 => Key::V,
        2 => Key::M,
        3 => Key::C,
        4 => Key::N,
        5 => Key::X,
        _ => bottom_key_late(step),
    }
}

#[doc = "The bottom row key one of the later steps teaches."]
const fn bottom_key_late(step: usize) -> Key {
    match step {
        6 => Key::B,
        _ => Key::Z,
    }
}

#[doc = "The home row key one step teaches, taken by position."]
const fn home_key_at(step: usize) -> Key {
    match step {
        1 => Key::F,
        2 => Key::J,
        3 => Key::D,
        4 => Key::K,
        5 => Key::S,
        _ => home_key_late(step),
    }
}

#[doc = "The home row key one of the later steps teaches."]
const fn home_key_late(step: usize) -> Key {
    match step {
        6 => Key::L,
        7 => Key::A,
        8 => Key::G,
        _ => Key::H,
    }
}
