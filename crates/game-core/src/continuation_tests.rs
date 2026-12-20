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
    let steps = steps_of(LessonId::TopRow);
    for step in FIRST..=steps {
        assert!(TOP_KEYS.contains(&top_step_key(step)), "step {step} teaches a top row key");
    }
}

#[test]
fn no_two_steps_of_the_next_lesson_teach_the_same_key() {
    let steps = steps_of(LessonId::TopRow);
    let mut seen = Vec::new();
    for step in FIRST..=steps {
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

#[doc = "The lesson two on from the first one."]
fn last_lesson() -> Lesson {
    let mut lesson = following();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    lesson.moved_on().unwrap_or_default()
}

#[test]
fn the_top_row_lesson_is_followed_by_one_more() {
    assert_eq!(following().id.next(), Some(LessonId::Last), "the top row is followed by one more");
}

#[test]
fn the_last_lesson_teaches_the_bottom_row() {
    let key = last_lesson().key();
    assert!(BOTTOM_KEYS.contains(&key), "the last lesson teaches a bottom row key");
}

#[test]
fn the_last_lesson_teaches_a_key_the_top_row_does_not() {
    let steps = steps_of(LessonId::Last);
    for step in FIRST..=steps {
        let key = bottom_step_key(step);
        assert!(!TOP_KEYS.contains(&key), "step {step} teaches a key the top row never taught");
    }
}

#[test]
fn no_two_steps_of_the_last_lesson_teach_the_same_key() {
    let steps = steps_of(LessonId::Last);
    let mut seen = Vec::new();
    for step in FIRST..=steps {
        let key = bottom_step_key(step);
        assert!(!seen.contains(&key), "step {step} teaches {key:?} a second time");
        seen.push(key);
    }
}

#[test]
fn the_last_lesson_can_be_walked_to_its_end() {
    let mut lesson = last_lesson();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    assert!(lesson.done(), "the last lesson can be played to its end");
}

#[test]
fn the_top_row_lesson_teaches_all_ten_of_its_keys() {
    let lesson = following();
    assert_eq!(lesson.steps(), 10, "the top row lesson has ten steps");
}

#[test]
fn the_home_row_lesson_has_nine_steps() {
    assert_eq!(Lesson::new().steps(), 9, "the home row lesson has nine steps");
}

#[test]
fn the_last_lesson_has_seven_steps() {
    assert_eq!(last_lesson().steps(), 7, "the bottom row lesson has seven steps");
}

#[test]
fn every_key_of_the_top_row_is_taught_by_its_lesson() {
    let lesson = following();
    for key in TOP_KEYS {
        assert!(lesson.learns(key), "the top row lesson teaches {key:?}");
    }
}

#[test]
fn the_top_row_lesson_closes_after_its_last_step() {
    let mut lesson = following();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    assert!(lesson.done(), "the top row lesson runs to its end");
    assert_eq!(lesson.step, 10, "the top row lesson ends on its tenth step");
}

#[test]
fn no_lesson_follows_the_last_one() {
    assert_eq!(LessonId::Last.next(), None, "nothing follows the last lesson");
}

#[test]
fn the_game_ends_after_the_last_lesson() {
    let mut lesson = last_lesson();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        let key = lesson.asked();
        lesson.tap(key);
        guard += 1;
    }
    assert!(lesson.moved_on().is_none(), "the game stops after the last lesson");
}
