#![doc = include_str!("../docs/targets/properties.md")]

use game_core::LessonId;
use game_save::{Progress, decode, encode};
use proptest::prelude::*;

fn any_lesson() -> impl Strategy<Value = LessonId> {
    prop_oneof![Just(LessonId::HomeKeys), Just(LessonId::TopRow), Just(LessonId::Last)]
}

proptest! {
    #[test]
    fn a_save_round_trips(lesson in any_lesson(), score: u32) {
        let want = Progress { found: true, lesson, score };
        prop_assert_eq!(decode(&encode(want)), want);
    }

    #[test]
    fn a_kept_save_never_moves_back(held in any_lesson(), passed in any_lesson(), score: u32) {
        let before = Progress { found: true, lesson: held, score: 0 };
        prop_assert!(before.kept(passed, score).lesson >= held);
    }

    #[test]
    fn a_kept_save_never_loses_score(old: u32, score: u32) {
        let before = Progress { found: true, lesson: LessonId::HomeKeys, score: old };
        prop_assert!(before.kept(LessonId::HomeKeys, score).score >= old);
    }

    #[test]
    fn any_text_decodes_without_a_panic(text in ".{0,40}") {
        prop_assert!(decode(&text).found);
    }
}
