use game_core::{Lesson, Player};
use proptest::prelude::*;

proptest! {
    #[test]
    fn new_player_always_starts_with_home_keys(_dummy in 0..100u32) {
        let player = Player::new();
        prop_assert_eq!(player.first_lesson(), Lesson::HomeKeys, "every new player starts with home keys");
    }
}
