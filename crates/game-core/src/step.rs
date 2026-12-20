use crate::keys::{keys_of_bottom, keys_of_home, keys_of_top};
use crate::{Key, LAST};

#[doc = "The keys the steps up to `step` teach, rest position skipped."]
#[must_use]
pub fn learned(step: usize) -> Vec<Key> {
    let mut keys = Vec::new();
    let mut index = 1;
    while index <= step && index <= LAST {
        keys.push(step_key(index));
        index += 1;
    }
    keys
}

#[doc = "The key one step teaches, in the order a player meets them."]
#[must_use]
pub const fn step_key(step: usize) -> Key {
    let keys = keys_of_home();
    if step < keys.len() { home_key_at(step) } else { Key::A }
}

#[doc = "The key one step of the top row lesson teaches, in the order a player meets them."]
#[must_use]
pub const fn top_step_key(step: usize) -> Key {
    let keys = keys_of_top();
    if step < keys.len() { top_key_at(step) } else { Key::P }
}

#[doc = "The top row key one step teaches, taken by position."]
const fn top_key_at(step: usize) -> Key {
    match step {
        1 => Key::Q,
        2 => Key::W,
        3 => Key::E,
        4 => Key::R,
        5 => Key::T,
        _ => top_key_late(step),
    }
}

#[doc = "The top row key one of the later steps teaches."]
const fn top_key_late(step: usize) -> Key {
    match step {
        6 => Key::Y,
        7 => Key::U,
        _ => Key::I,
    }
}

#[doc = "The key one step of a lesson teaches, in the order a player meets them."]
#[must_use]
pub const fn row_step_key(id: crate::LessonId, step: usize) -> Key {
    if id.teaches_bottom_row() {
        bottom_step_key(step)
    } else if id.teaches_top_row() {
        top_step_key(step)
    } else {
        step_key(step)
    }
}

#[doc = "The key one step of the bottom row lesson teaches, in the order a player meets them."]
#[must_use]
pub const fn bottom_step_key(step: usize) -> Key {
    let keys = keys_of_bottom();
    if step < keys.len() { bottom_key_at(step) } else { Key::M }
}

#[doc = "The bottom row key one step teaches, taken by position."]
const fn bottom_key_at(step: usize) -> Key {
    match step {
        1 => Key::Z,
        2 => Key::X,
        3 => Key::C,
        4 => Key::V,
        5 => Key::B,
        _ => bottom_key_late(step),
    }
}

#[doc = "The bottom row key one of the later steps teaches."]
const fn bottom_key_late(step: usize) -> Key {
    match step {
        6 => Key::N,
        _ => Key::M,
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
        _ => Key::A,
    }
}
