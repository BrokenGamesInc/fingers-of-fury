#![doc = "Cucumber steps for the block breaker scenarios."]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]
use super::world::GameState;
use cucumber::{given, then, when};
use game_core::{Board, COLUMNS, Key, settle};

#[given("a fresh block breaker")]
const fn fresh_board(world: &mut GameState) {
    let state = world;
    state.board = Board::new();
    state.lives = state.board.lives;
    state.paddle = state.board.paddle;
    state.ball = state.board.ball.column;
}

#[given("a block breaker with one block left")]
const fn one_block_left(world: &mut GameState) {
    let state = world;
    let column = state.board.ball.column;
    let mut wall = state.board.wall;
    let mut index = 0;
    while index < COLUMNS {
        if index != column {
            wall = wall.cleared(index);
        }
        index += 1;
    }
    state.board = Board { wall, ..Board::new() };
}

#[given("a block breaker with the ball in play")]
const fn ball_in_play(world: &mut GameState) {
    fresh_board(world);
}

#[doc = "Parks the paddle one column left of the ball, so 'toward' and 'away' are defined."]
#[given("the paddle sits left of the ball")]
const fn paddle_left_of_ball(world: &mut GameState) {
    world.board = Board { paddle: world.board.ball.column - 1, ..world.board };
    world.paddle = world.board.paddle;
}

#[given("a block breaker with no lives left")]
const fn no_lives(world: &mut GameState) {
    fresh_board(world);
    world.board = Board { lives: 0, ..world.board };
    world.lives = 1;
}

#[when("the game starts")]
const fn start_game(world: &mut GameState) {
    let state = world;
    state.paddle = state.board.paddle;
    state.ball = state.board.ball.column;
}

#[doc = "The right index finger reaches J, which steps the paddle right."]
#[when("the player taps the key that reaches right")]
const fn tap_right(world: &mut GameState) {
    let before = world.board.paddle;
    world.board = game_core::tap_paddle(&world.board, Key::J);
    world.paddle = before;
}

#[doc = "The left index finger reaches F, which steps the paddle left."]
#[when("the player taps the key that reaches left")]
const fn tap_wrong(world: &mut GameState) {
    let before = world.board.paddle;
    world.board = game_core::tap_paddle(&world.board, Key::F);
    world.paddle = before;
}

#[when("the paddle settles under the ball")]
const fn paddle_under(world: &mut GameState) {
    world.cleared = world.board.ball.column;
    world.board = settle(&world.board);
    world.ball = world.board.ball.column;
    world.paddle = world.board.paddle;
}

#[when("the player clears it")]
const fn clear_it(world: &mut GameState) {
    world.board = settle(&world.board);
}

#[when("the ball falls past the paddle")]
const fn ball_falls(world: &mut GameState) {
    let dropped = game_core::drop_ball(&world.board);
    world.board = settle(&dropped);
}

#[then("the paddle sits under the ball")]
fn paddle_under_ball(world: &mut GameState) {
    let state = world;
    assert_eq!(state.paddle, state.ball, "the paddle starts under the ball");
}

#[then("the paddle moves one column toward the ball")]
fn moved_toward(world: &mut GameState) {
    assert_eq!(world.paddle + 1, world.board.paddle, "the paddle stepped right toward the ball");
}

#[then("the paddle moves away from the ball")]
fn moved_away(world: &mut GameState) {
    assert_eq!(world.paddle - 1, world.board.paddle, "the paddle stepped left away from the ball");
}

#[then("that block is cleared")]
fn block_cleared(world: &mut GameState) {
    assert!(world.board.score() > 0, "clearing a block scored");
    assert!(!world.board.wall.used_at(world.cleared), "the column the paddle stood in is cleared");
    assert_eq!(world.board.paddle, world.cleared, "the paddle stayed under the column it cleared");
}

#[then("the round is won")]
fn round_won(world: &mut GameState) {
    assert!(world.board.won(), "an empty wall wins the round");
}

#[then("one life is gone")]
fn life_gone(world: &mut GameState) {
    let state = world;
    assert_eq!(state.board.lives, state.lives - 1, "a missed ball costs one life");
}

#[then("the board is already lost")]
fn board_lost(world: &mut GameState) {
    assert!(world.board.lost(), "a board with no lives left has already lost");
}
