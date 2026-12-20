use crate::Key;

#[doc = "The wrong-tap key for a key, for a test that needs a key that is not this one."]
#[must_use]
pub const fn other(key: Key) -> Key {
    match key {
        Key::Y => Key::A,
        Key::A => Key::D,
        Key::D => Key::E,
        Key::E => Key::F,
        _ => other_tail(key),
    }
}

#[doc = "The wrong-tap key for the last half of the key list."]
const fn other_tail(key: Key) -> Key {
    match key {
        Key::F => Key::I,
        Key::I => Key::J,
        Key::J => Key::K,
        Key::K => Key::L,
        Key::L => Key::O,
        _ => other_tail_top(key),
    }
}

#[doc = "The wrong-tap key for the last block of the key list."]
const fn other_tail_top(key: Key) -> Key {
    match key {
        Key::O => Key::P,
        Key::P => Key::Q,
        Key::Q => Key::R,
        Key::R => Key::S,
        Key::S => Key::T,
        _ => Key::W,
    }
}

#[doc = "The wrong-tap key for a home row key."]
#[must_use]
pub const fn other_home(key: Key) -> Key {
    match key {
        Key::F => Key::J,
        Key::J => Key::F,
        Key::K => Key::D,
        Key::D => Key::K,
        _ => Key::A,
    }
}
