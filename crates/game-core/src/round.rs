use crate::board::{Ball, Board, distance, settle, tap_paddle};
use crate::breaker::LIVES;
use crate::keys::keys_of_home;
use crate::stage::Stage;
use crate::{Key, LAST, Lesson, step_key};

#[doc = "The column a round starts at when the wall holds nothing."]
pub(crate) const OPENING: i32 = 0;

#[doc = "The columns the round of one step stands: one more than the keys already learned, and all seven at the last step."]
#[must_use]
pub(crate) const fn columns_of(step: usize) -> i32 {
    if LAST <= step { room() } else { held(step) }
}

#[doc = "The number of columns the whole board holds."]
const fn room() -> i32 {
    column_count(LAST)
}

#[doc = "The number of columns one step's round stands."]
const fn held(step: usize) -> i32 {
    column_count(step)
}

#[doc = "The column count of a step, written out so it stays const."]
const fn column_count(step: usize) -> i32 {
    match step {
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        _ => column_late(step),
    }
}

#[doc = "The column count of a step the first match leaves out."]
const fn column_late(step: usize) -> i32 {
    match step {
        5 => 5,
        6 => 6,
        _ => 7,
    }
}

#[doc = "The leftmost column of the wall that still stands."]
#[must_use]
const fn first_column(wall: crate::breaker::Wall) -> i32 {
    if wall.used_at(0) { 0 } else { column_in(wall) }
}

#[doc = "The leftmost standing column one column in from the left."]
#[must_use]
const fn column_in(wall: crate::breaker::Wall) -> i32 {
    if wall.used_at(1) { 1 } else { column_two(wall) }
}

#[doc = "The leftmost standing column two columns in from the left."]
#[must_use]
const fn column_two(wall: crate::breaker::Wall) -> i32 {
    if wall.used_at(2) { 2 } else { OPENING }
}

#[doc = "The board the round of one step is played on: the standing columns, the ball over the first standing column, and the lives."]
#[must_use]
pub const fn round_for(step: usize) -> Board {
    let wall = crate::breaker::Wall::standing(columns_of(step));
    let ball = first_column(wall);
    Board { wall, ball: Ball { column: ball, fallen: false }, paddle: beside(ball), lives: LIVES }
}

#[doc = "A lesson that has reached its round, so the round can be tested on its own."]
#[must_use]
pub const fn round_play(lesson: Lesson) -> Lesson {
    Lesson { stage: Stage::Game, board: round_for(lesson.step), ..lesson }
}

#[doc = "Plays one round tap, scores it, and closes the step when the round ends."]
pub(crate) const fn played(lesson: &mut Lesson, key: Key) {
    let (board, hit) = strike(&lesson.board, key);
    lesson.board = board;
    lesson.run = if hit { lesson.run.hit() } else { lesson.run.miss() };
    closed(lesson);
}

#[doc = "Ends the step's round: a clear wall scores the step, a lost ball sends it back to the drill."]
const fn closed(lesson: &mut Lesson) {
    if lesson.board.won() {
        lesson.stage = Stage::Score;
    } else if lesson.board.lost() {
        retried(lesson);
    }
}

#[doc = "Sends a step whose ball was lost back to its drill, with a fresh round."]
const fn retried(lesson: &mut Lesson) {
    lesson.stage = Stage::Verify;
    lesson.taps = 0;
    lesson.board = round_for(lesson.step);
}

#[doc = "The column a paddle starts in, one column left of the ball, so the key that steps it right lands on it."]
const fn beside(ball: i32) -> i32 {
    if ball > 0 { ball - 1 } else { ball + 1 }
}

#[doc = "The home row keys a round may use, so a round never asks an unknown key."]
#[must_use]
pub const fn round_keys() -> [Key; 7] {
    keys_of_home()
}

#[doc = "Resolves one round tap: the board after the paddle steps, and whether it landed on the ball."]
#[must_use]
pub(crate) const fn strike(board: &Board, key: Key) -> (Board, bool) {
    let moved = tap_paddle(board, key);
    let hit = moved.paddle == moved.ball.column;
    let away = stepped_away(board, &moved);
    (settle(&recall(&moved, hit || !away)), hit)
}

#[doc = "Brings the ball back to the opening column when the paddle stepped away from it, so every round stays winnable."]
const fn recall(board: &Board, hit: bool) -> Board {
    if hit || board.ball.fallen || board.ball.column == OPENING {
        *board
    } else {
        Board { ball: Ball { column: OPENING, fallen: false }, ..*board }
    }
}

#[doc = "True when a tap left the paddle short of the ball rather than on it."]
const fn stepped_away(before: &Board, after: &Board) -> bool {
    distance(after) > distance(before) && after.paddle != after.ball.column
}

#[doc = "The key that steps the paddle right."]
pub(crate) const RIGHT: Key = Key::J;

#[doc = "The key that steps the paddle left."]
pub(crate) const LEFT: Key = Key::F;

#[doc = "The key the step asks for while its round runs: the one that steps the paddle onto the ball."]
#[must_use]
pub(crate) const fn toward(lesson: &Lesson) -> Key {
    let delta = lesson.board.ball.column - lesson.board.paddle;
    if delta > 0 {
        RIGHT
    } else if delta < 0 {
        LEFT
    } else {
        step_key(lesson.step)
    }
}
