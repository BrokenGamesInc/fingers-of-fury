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
    for step in FIRST..=steps_of(LessonId::HomeKeys) {
        assert!(keys_of_home().contains(&step_key(step)), "step {step} teaches a home key");
    }
}

#[test]
fn no_two_steps_teach_the_same_key() {
    let steps = steps_of(LessonId::HomeKeys);
    let mut seen = Vec::new();
    for step in FIRST..=steps {
        let key = step_key(step);
        assert!(!seen.contains(&key), "step {step} teaches {key:?} a second time");
        seen.push(key);
    }
}

#[test]
fn the_learned_keys_grow_one_per_step() {
    let steps = steps_of(LessonId::HomeKeys);
    assert_eq!(learned(FIRST).len(), 1, "the first step teaches F");
    assert_eq!(learned(steps).len(), steps, "every step adds one key");
}

#[test]
fn a_learned_key_is_never_unlearned() {
    let steps = steps_of(LessonId::HomeKeys);
    let wide = learned(steps);
    for step in FIRST..steps {
        for key in learned(step) {
            assert!(wide.contains(&key), "what is learned stays learned");
        }
    }
}
