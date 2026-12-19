use super::*;

#[test]
fn new_player_starts_first_lesson() {
    let player = Player::new();
    assert_eq!(player.first_lesson(), Lesson::HomeKeys, "a new player starts with home keys");
}
