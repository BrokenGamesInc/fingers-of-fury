#![doc = "The key generator of the property tests."]

use game_core::Key;
use proptest::prelude::*;

#[doc = "Every key of the game, for the generator."]
const ALL_KEYS: [Key; 17] = [
    Key::A,
    Key::D,
    Key::E,
    Key::F,
    Key::I,
    Key::J,
    Key::K,
    Key::L,
    Key::O,
    Key::P,
    Key::Q,
    Key::R,
    Key::S,
    Key::T,
    Key::U,
    Key::W,
    Key::Y,
];

#[doc = "Draws one of the game's keys."]
pub(crate) fn any_key() -> impl Strategy<Value = Key> {
    (0..ALL_KEYS.len()).prop_map(|index| ALL_KEYS.get(index).copied().unwrap_or(Key::F))
}
