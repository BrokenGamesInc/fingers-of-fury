use super::*;

#[doc = "A lesson the player has walked through to its end."]
fn passed() -> Lesson {
    let mut lesson = Lesson::new();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    lesson
}

#[doc = "The lesson that follows a passed one."]
fn following() -> Lesson {
    passed().moved_on().unwrap_or_default()
}

#[test]
fn a_passed_lesson_moves_on_to_the_top_row() {
    assert_eq!(following().id, LessonId::TopRow, "the home row is followed by the top row");
}

#[test]
fn the_next_lesson_teaches_a_key_of_its_own_row() {
    let key = following().key();
    assert!(TOP_KEYS.contains(&key), "the next lesson teaches a top row key");
}

#[test]
fn every_step_of_the_next_lesson_teaches_a_top_row_key() {
    for step in FIRST..=LAST {
        assert!(TOP_KEYS.contains(&top_step_key(step)), "step {step} teaches a top row key");
    }
}

#[test]
fn no_two_steps_of_the_next_lesson_teach_the_same_key() {
    let mut seen = Vec::new();
    for step in FIRST..=LAST {
        let key = top_step_key(step);
        assert!(!seen.contains(&key), "step {step} teaches {key:?} a second time");
        seen.push(key);
    }
}

#[test]
fn the_next_lesson_can_be_walked_to_its_end() {
    let mut lesson = following();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    assert!(lesson.done(), "the next lesson can be played to its end");
}

#[test]
fn the_next_lesson_passes_when_it_is_won() {
    let mut lesson = following();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    assert!(lesson.passed(), "a walked next lesson is passed");
}
