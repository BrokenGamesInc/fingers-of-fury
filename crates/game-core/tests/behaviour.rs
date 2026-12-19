use cucumber::{World, given, then, when};
use game_core::{Lesson, Player};

#[derive(Debug, Default, World)]
struct GameState {
    player: Player,
    lesson: Option<Lesson>,
}

#[given("a new player with no progress")]
const fn a_new_player(world: &mut GameState) {
    world.player = Player::new();
}

#[when("they start the first lesson")]
const fn start_first_lesson(world: &mut GameState) {
    world.lesson = Some(world.player.first_lesson());
}

#[then("they see F and J as home keys")]
fn home_keys_shown(world: &mut GameState) {
    if world.lesson.is_none() {
        world.lesson = Some(world.player.first_lesson());
    }
    assert_eq!(world.lesson, Some(Lesson::HomeKeys), "the first lesson is home keys");
}

fn main() {
    futures::executor::block_on(GameState::cucumber().fail_on_skipped().run_and_exit("features"));
}
