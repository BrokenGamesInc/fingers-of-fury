use crate::keys::keys_of_home;
use crate::{Finger, Key};

#[doc = "One step of teaching: where a key sits and which finger reaches it."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    #[doc = "The key this step teaches, or None for the resting position."]
    pub key: Option<Key>,
    #[doc = "The finger that reaches the key."]
    pub finger: Option<Finger>,
}

#[doc = "The resting position, which teaches no key."]
#[must_use]
const fn rest() -> Step {
    Step { key: None, finger: None }
}

#[doc = "One key and the finger that reaches it."]
#[must_use]
const fn step(key: Key, finger: Finger) -> Step {
    Step { key: Some(key), finger: Some(finger) }
}

#[doc = "The key and finger of each home row step, in the order a player meets them."]
const HOME_STEPS: [Step; 9] = [
    step(Key::F, Finger::LeftIndex),
    step(Key::J, Finger::RightIndex),
    step(Key::D, Finger::LeftMiddle),
    step(Key::K, Finger::RightMiddle),
    step(Key::S, Finger::LeftRing),
    step(Key::L, Finger::RightRing),
    step(Key::A, Finger::LeftPinky),
    step(Key::G, Finger::LeftIndex),
    step(Key::H, Finger::RightIndex),
];

#[doc = "The steps of the home row lesson, resting position first."]
#[must_use]
pub const fn home_steps() -> [Step; 10] {
    STEPS
}

#[doc = "The resting position followed by the home row steps."]
const STEPS: [Step; 10] = [
    rest(),
    HOME_STEPS[0],
    HOME_STEPS[1],
    HOME_STEPS[2],
    HOME_STEPS[3],
    HOME_STEPS[4],
    HOME_STEPS[5],
    HOME_STEPS[6],
    HOME_STEPS[7],
    HOME_STEPS[8],
];

#[doc = "The keys taught by the first `count` steps."]
#[must_use]
pub fn taught_keys(steps: &[Step], count: usize) -> Vec<Key> {
    let mut keys = Vec::new();
    for entry in steps.iter().take(count) {
        let Some(key) = entry.key else { continue };
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

#[doc = "The keys a drill of `count` steps asks for, in order."]
#[must_use]
pub fn drill_sequence(steps: &[Step], count: usize) -> Vec<Key> {
    let keys = taught_keys(steps, count);
    let mut sequence = Vec::new();
    for key in keys {
        sequence.push(key);
    }
    sequence
}

#[doc = "The finger that reaches a key, or None for the resting position."]
#[must_use]
pub const fn finger_for(step: &Step) -> Option<Finger> {
    step.finger
}

#[doc = "The home keys a lesson of the home row may use."]
#[must_use]
pub const fn home_key_set() -> [Key; 9] {
    keys_of_home()
}

#[doc = "The finger a teaching step names, so the shell can show which finger to use."]
#[must_use]
pub const fn step_finger(taught: usize) -> Option<Finger> {
    Some(finger_of_step(taught.saturating_sub(1)))
}

#[doc = "The finger that reaches the step at one index."]
const fn finger_of_step(index: usize) -> Finger {
    match index {
        0 => Finger::LeftIndex,
        1 => Finger::RightIndex,
        2 => Finger::LeftMiddle,
        3 => Finger::RightMiddle,
        _ => finger_of_step_rest(index),
    }
}

#[doc = "The finger that reaches one of the steps the first match leaves out."]
const fn finger_of_step_rest(index: usize) -> Finger {
    match index {
        4 => Finger::LeftRing,
        5 => Finger::RightRing,
        6 => Finger::LeftPinky,
        _ => finger_of_step_last(index),
    }
}

#[doc = "The finger that reaches one of the last two steps."]
const fn finger_of_step_last(index: usize) -> Finger {
    match index {
        7 => Finger::LeftIndex,
        _ => Finger::RightIndex,
    }
}
