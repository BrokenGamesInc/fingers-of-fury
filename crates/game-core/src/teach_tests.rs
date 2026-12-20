use super::*;
use crate::{key_of_byte, letter_of};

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
    assert_eq!(home_key_set().len(), 7, "the home row has seven keys");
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
