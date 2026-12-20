#![doc = "Property tests for the console loop that drives a lesson."]
use game_core::{Lesson, key_of_byte};
use game_shell::{Input, apply};
use proptest::prelude::*;

#[doc = "One byte that names no lesson key."]
fn non_key_byte() -> impl Strategy<Value = u8> {
    any::<u8>().prop_filter("not a lesson key", |byte| key_of_byte(*byte).is_none())
}

proptest! {
    #[test]
    fn a_key_byte_always_reaches_the_lesson(byte in any::<u8>()) {
        let mut lesson = Lesson::new();
        let before = lesson;
        let outcome = apply(&mut lesson, byte);
        let expected = key_of_byte(byte).map_or(Input::Ignored, |_| Input::Key);
        prop_assert_eq!(outcome, expected);
        if outcome == Input::Ignored {
            prop_assert_eq!(lesson, before, "an ignored byte leaves the lesson alone");
        }
    }

    #[test]
    fn a_byte_that_names_no_key_is_ignored(byte in non_key_byte()) {
        let mut lesson = Lesson::new();
        let before = lesson;
        prop_assert_eq!(key_of_byte(byte), None, "the byte names no key");
        prop_assert_eq!(apply(&mut lesson, byte), Input::Ignored);
        prop_assert_eq!(lesson, before, "the lesson did not move");
    }
}
