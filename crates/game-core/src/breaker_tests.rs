use super::*;

#[doc = "The points a fully cleared wall is worth."]
fn whole_wall() -> u32 {
    u32::try_from(COLUMNS).unwrap_or(0) * ROWS
}

#[doc = "Plays `steps` taps, always choosing the key that moves the paddle toward the ball."]
fn play(steps: u32) -> Board {
    let mut board = Board::new();
    for _ in 0..steps {
        let key = if board.paddle < board.ball.column { Key::J } else { Key::F };
        board = settle(&tap_paddle(&board, key));
        if board.lost() {
            board = Board { lives: LIVES, ball: Ball { column: MIDDLE, fallen: false }, ..board };
        }
    }
    board
}

#[test]
fn a_fresh_board_has_a_full_wall_and_one_ball() {
    let board = Board::new();
    assert!(board.wall.used(), "the wall starts with blocks");
    assert!(!board.ball.fallen, "the ball has not fallen yet");
}

#[test]
fn the_paddle_starts_under_the_ball() {
    let board = Board::new();
    assert_eq!(board.paddle, board.ball.column, "the paddle starts aligned with the ball");
}

#[test]
fn a_correct_tap_moves_the_paddle_toward_the_ball() {
    let board = Board { paddle: 0, ..Board::new() };
    let moved = tap_paddle(&board, Key::J);
    assert!(closer(&moved, &board), "a correct tap moves it closer to the ball");
}

#[test]
fn a_wrong_tap_moves_the_paddle_away() {
    let board = Board { paddle: 0, ..Board::new() };
    let moved = tap_paddle(&board, Key::F);
    assert!(!closer(&moved, &board), "a wrong tap moves it away from the ball");
}

#[test]
fn the_paddle_stays_inside_the_board() {
    let mut board = Board::new();
    for _ in 0..40 {
        board = tap_paddle(&board, Key::J);
    }
    assert!(board.paddle < COLUMNS, "the paddle never leaves the right edge");
    for _ in 0..80 {
        board = tap_paddle(&board, Key::F);
    }
    assert!(board.paddle >= 0, "the paddle never leaves the left edge");
}

#[test]
fn landing_on_a_block_clears_it() {
    let board = Board::new();
    let settled = settle(&board);
    assert!(!settled.wall.used_at(MIDDLE), "a block under the paddle is cleared");
}

#[test]
fn a_paddle_under_a_block_clears_it() {
    let board = Board { paddle: MIDDLE, ..Board::new() };
    assert_eq!(
        settle(&board).wall,
        board.wall.cleared(MIDDLE),
        "the block under the paddle clears"
    );
}

#[test]
fn a_paddle_over_a_cleared_column_clears_nothing() {
    let board = Board { wall: board_wall(), ..Board::new() };
    assert_eq!(settle(&board).wall, board.wall, "a cleared column holds nothing to clear");
}

#[doc = "A wall with the middle column already cleared."]
const fn board_wall() -> Wall {
    Wall::full().cleared(MIDDLE)
}

#[test]
fn a_missed_ball_costs_a_life() {
    let board = drop_ball(&Board::new());
    assert_eq!(settle(&board).lives, LIVES - 1, "a ball that falls costs one life");
}

#[test]
fn clearing_the_wall_wins() {
    let board = Board { wall: Wall::empty(), ..Board::new() };
    assert!(board.won(), "an empty wall is a win");
}

#[test]
fn losing_every_ball_loses() {
    let mut board = Board::new();
    for _ in 0..4 {
        board = settle(&drop_ball(&board));
    }
    assert!(board.lost(), "no lives left is a loss");
}

#[test]
fn the_same_taps_always_give_the_same_board() {
    assert_eq!(play(37), play(37), "the game is deterministic: no ambient randomness");
}

#[test]
fn playing_clears_blocks_and_scores_them() {
    let board = play(30);
    assert!(board.score() > 0, "clearing a block scores");
    assert!(board.score() <= whole_wall(), "the score cannot pass the whole wall");
}

#[test]
fn a_win_scores_the_wall_it_clears() {
    let board = Board { wall: Wall::empty(), ..Board::new() };
    assert!(board.won(), "an empty wall is a win");
    assert_eq!(board.score(), whole_wall(), "a cleared wall scores every block it held");
}

#[test]
fn a_full_wall_scores_nothing() {
    assert_eq!(Board::new().score(), 0, "a wall still holding every block scores nothing");
}

#[test]
fn clearing_a_column_scores_its_rows() {
    let wall = Wall::full().cleared(MIDDLE);
    let board = Board { wall, ..Board::new() };
    assert_eq!(board.score(), ROWS, "one column holds one point per row");
}

#[test]
fn the_score_never_passes_the_whole_wall() {
    let board = play(60);
    assert!(board.score() <= whole_wall(), "the score is capped by the wall");
}
