#![doc = "Property tests for the first lesson."]
use game_core::{Key, Lesson, Player, Progress, Stage, next};
use proptest::prelude::*;

proptest! {
    #[test]
    fn new_player_always_starts_with_home_keys(_dummy in 0..100u32) {
        let player = Player::new();
        prop_assert_eq!(player.first_lesson(), Lesson::HomeKeys, "every new player starts with home keys");
    }

    #[test]
    fn drill_taps_never_exceed_twenty(n in 0..1000u32) {
        let keys = [Key::F, Key::J];
        let mut progress = Progress::new();
        for i in 0..n {
            let key = keys[usize::try_from(i % 2).unwrap_or(0)];
            progress = next(&progress, key);
            if matches!(progress.stage, Stage::Drill) {
                prop_assert!(progress.taps <= 20, "drill taps never exceed 20");
            }
        }
    }

    #[test]
    fn wrong_keys_never_advance_taps(n in 0..200u32) {
        let mut progress = Progress::new();
        for _ in 0..n {
            let wrong = match progress.expected {
                Some(Key::F) => Key::J,
                _ => Key::F,
            };
            progress = next(&progress, wrong);
        }
        prop_assert_eq!(progress.taps, 0, "wrong keys never count");
    }

    #[test]
    fn stage_reaches_paddle_after_twenty_correct(n in 20..60u32) {
        let mut progress = Progress::new();
        for _ in 0..n {
            progress = next(&progress, progress.expected.unwrap_or(Key::F));
        }
        prop_assert_ne!(progress.stage, Stage::Drill, "correct taps leave the drill stage");
    }
}
