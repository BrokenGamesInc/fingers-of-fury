#![doc = "Tests for the keys a lesson teaches, one per step."]

use super::*;

#[test]
fn a_new_lesson_teaches_its_first_key() {
    let lesson = Lesson::new();
    assert_eq!(lesson.step, FIRST, "the lesson opens on the first step");
    assert_eq!(lesson.key(), Key::F, "the first key taught is F");
}

#[test]
fn every_step_names_a_key_of_the_home_row() {
    for step in FIRST..=LAST {
        assert!(keys_of_home().contains(&step_key(step)), "step {step} teaches a home key");
    }
}

#[test]
fn no_two_steps_teach_the_same_key() {
    let keys = learned(LAST);
    for (index, key) in keys.iter().enumerate() {
        assert!(!keys[index + 1..].contains(key), "each step teaches a new key");
    }
}

#[test]
fn the_learned_keys_grow_one_per_step() {
    assert_eq!(learned(FIRST).len(), 1, "the first step teaches F");
    assert_eq!(learned(LAST).len(), LAST, "every step adds one key");
}

#[test]
fn a_learned_key_is_never_unlearned() {
    let wide = learned(LAST);
    for step in FIRST..LAST {
        for key in learned(step) {
            assert!(wide.contains(&key), "what is learned stays learned");
        }
    }
}
