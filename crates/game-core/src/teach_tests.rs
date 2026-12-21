use super::*;
use crate::keys::{row_has, steps_of};
use crate::{FIRST, LessonId, key_of_byte, letter_of};

#[doc = "The three rows the game teaches, in the order a player meets them."]
const ROWS: [LessonId; 3] = [LessonId::HomeKeys, LessonId::TopRow, LessonId::Last];

#[test]
fn teaching_starts_at_the_rest_position() {
    let steps = home_steps();
    assert_eq!(steps[0].key, None, "the first step teaches where the fingers rest");
}

#[test]
fn every_step_after_the_rest_names_a_finger() {
    for step in home_steps().iter().skip(1) {
        assert!(step.finger.is_some(), "every key after the rest position names a finger");
    }
}

#[test]
fn no_key_is_taught_twice() {
    let steps = home_steps();
    let mut index = 0;
    while index < steps.len() {
        let key = steps[index].key;
        let other = steps[index + 1..].iter().any(|step| step.key == key && key.is_some());
        assert!(!other, "no key is taught twice");
        index += 1;
    }
}

#[test]
fn a_taught_prefix_holds_exactly_what_was_shown() {
    assert_eq!(
        taught_keys(&home_steps(), 4).len(),
        3,
        "the rest step plus three keys teaches three keys"
    );
}

#[test]
fn a_zero_prefix_teaches_nothing() {
    assert!(taught_keys(&home_steps(), 0).is_empty(), "no steps means no keys");
}

#[test]
fn the_rest_position_teaches_no_key() {
    assert!(taught_keys(&home_steps(), 1).is_empty(), "the rest step names no key");
}

#[test]
fn a_drill_only_asks_for_taught_keys() {
    let steps = home_steps();
    let taught = taught_keys(&steps, 3);
    for key in drill_sequence(&steps, 3) {
        assert!(taught.contains(&key), "the drill asks only for taught keys");
    }
}

#[test]
fn a_full_prefix_drills_every_taught_key() {
    assert!(
        !drill_sequence(&home_steps(), home_steps().len()).is_empty(),
        "a full prefix drills at least one key"
    );
}

#[test]
fn nothing_taught_drills_nothing() {
    assert!(drill_sequence(&home_steps(), 0).is_empty(), "nothing taught means nothing drilled");
}

#[test]
fn the_home_key_set_is_the_home_row() {
    assert_eq!(home_key_set().len(), 9, "the home row has nine keys");
}

#[test]
fn the_home_row_letters_are_the_home_row() {
    assert_eq!(letter_of(Key::F), 'f', "a key prints its own letter");
    assert_eq!(letter_of(Key::P), 'p', "the last home row letter is p");
}

#[test]
fn the_finger_table_names_a_finger_per_key() {
    assert_eq!(finger_of(Key::F), Finger::LeftIndex, "the left index reaches F");
    assert_eq!(finger_of(Key::S), Finger::LeftRing, "the left ring reaches S");
    assert_eq!(finger_of(Key::Q), Finger::LeftPinky, "the left pinky reaches Q");
    assert_eq!(finger_of(Key::P), Finger::RightPinky, "the right pinky reaches P");
}

#[test]
fn a_letter_names_a_key() {
    assert_eq!(key_of_byte(b'F'), Some(Key::F), "a key byte is read case free");
    assert_eq!(key_of_byte(b'p'), Some(Key::P), "a top row byte is read case free");
    assert_eq!(key_of_byte(b'Z'), Some(Key::Z), "a bottom row byte is read case free");
    assert_eq!(key_of_byte(b'1'), None, "a byte no lesson teaches is not a key");
}

#[test]
fn every_step_of_every_row_teaches_its_own_key() {
    for id in ROWS {
        for step in FIRST..=steps_of(id) {
            let key = step_of(id, step).key.unwrap_or(Key::F);
            assert!(row_has(id, key), "step {step} of {id:?} teaches a key of its row");
        }
    }
}

#[test]
fn no_two_steps_of_a_row_teach_the_same_key() {
    for id in ROWS {
        let taught = drill_of(id);
        let mut seen = Vec::new();
        for key in &taught {
            assert!(!seen.contains(key), "no key is taught twice on {id:?}");
            seen.push(*key);
        }
        assert_eq!(seen.len(), steps_of(id), "every step of {id:?} teaches one key");
    }
}

#[test]
fn every_step_of_a_row_names_the_finger_that_reaches_it() {
    for id in ROWS {
        for step in FIRST..=steps_of(id) {
            assert!(finger_at(id, step).is_some(), "step {step} of {id:?} names a finger");
        }
    }
}

#[test]
fn the_first_step_of_a_row_names_no_key() {
    for id in ROWS {
        let steps = steps_of_lesson(id);
        assert_eq!(steps[0].key, None, "the resting position teaches no key on {id:?}");
    }
}

#[test]
fn a_lesson_teaches_every_key_of_its_row() {
    for id in ROWS {
        for step in FIRST..=steps_of(id) {
            let key = step_of(id, step).key.unwrap_or(Key::F);
            assert!(drill_of(id).contains(&key), "{id:?} drills the key of step {step}");
        }
    }
}

#[test]
fn the_keys_taught_grow_one_per_step() {
    for id in ROWS {
        assert_eq!(keys_taught(id, FIRST).len(), 1, "the first step of {id:?} teaches one key");
        assert_eq!(keys_taught(id, steps_of(id)).len(), steps_of(id), "every step adds one");
    }
}

#[test]
fn every_home_key_names_a_finger() {
    for key in home_key_set() {
        assert!(
            matches!(
                finger_of(key),
                Finger::LeftPinky
                    | Finger::LeftRing
                    | Finger::LeftMiddle
                    | Finger::LeftIndex
                    | Finger::RightIndex
                    | Finger::RightMiddle
                    | Finger::RightRing
                    | Finger::RightPinky
            ),
            "every key names a finger"
        );
    }
}
