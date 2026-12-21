use crate::keys::{keys_of_home, steps_of};
use crate::{Finger, Key, LessonId, SLOTS, finger_of, row_step_key};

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

#[doc = "The key and the finger of one step, read out of the step tables."]
#[must_use]
pub const fn step_of(id: LessonId, step: usize) -> Step {
    let key = row_step_key(id, step);
    Step { key: Some(key), finger: Some(finger_of(key)) }
}

#[doc = "The resting position followed by the steps one lesson teaches."]
#[doc = "The table is fixed at the widest row, so every lesson shares one size."]
#[must_use]
pub const fn steps_of_lesson(id: LessonId) -> [Step; SLOTS] {
    let mut steps = [rest(); SLOTS];
    let mut index = 1;
    let count = steps_of(id);
    while index <= count {
        steps = placed(steps, id, index);
        index += 1;
    }
    steps
}

#[doc = "The step table with one more key placed in its next slot."]
#[must_use]
const fn placed(mut slots: [Step; SLOTS], id: LessonId, index: usize) -> [Step; SLOTS] {
    match index {
        0 => slots[0] = step_of(id, 0),
        1 => slots[1] = step_of(id, 1),
        2 => slots[2] = step_of(id, 2),
        3 => slots[3] = step_of(id, 3),
        _ => placed_late(&mut slots, id, index),
    }
    slots
}

#[doc = "The step table with one of the later keys placed in its slot."]
const fn placed_late(slots: &mut [Step; SLOTS], id: LessonId, index: usize) {
    match index {
        4 => slots[4] = step_of(id, 4),
        5 => slots[5] = step_of(id, 5),
        6 => slots[6] = step_of(id, 6),
        7 => slots[7] = step_of(id, 7),
        _ => placed_last(slots, id, index),
    }
}

#[doc = "The step table with one of the last four keys placed in its slot."]
const fn placed_last(slots: &mut [Step; SLOTS], id: LessonId, index: usize) {
    match index {
        8 => slots[8] = step_of(id, 8),
        9 => slots[9] = step_of(id, 9),
        _ => slots[10] = step_of(id, 10),
    }
}

#[doc = "The keys the steps of one lesson teach up to `step`."]
#[doc = "The count counts the steps, so the resting position sits before them."]
#[must_use]
pub fn keys_taught(id: LessonId, step: usize) -> Vec<Key> {
    let steps = steps_of_lesson(id);
    taught_keys(&steps, step.saturating_add(1))
}

#[doc = "The keys one lesson's drill asks for, in the order it teaches them."]
#[must_use]
pub fn drill_of(id: LessonId) -> Vec<Key> {
    keys_taught(id, steps_of(id))
}

#[doc = "The finger one step of one lesson names, or None for the resting position."]
#[must_use]
pub const fn finger_at(id: LessonId, step: usize) -> Option<Finger> {
    step_of(id, step).finger
}
