use crate::Key;
use crate::breaker::{COLUMNS, LIVES, MIDDLE, ROWS, Wall, left_of_home};

#[doc = "The ball: the column it is over, and whether it has already fallen."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ball {
    #[doc = "The column the ball is over."]
    pub column: i32,
    #[doc = "True once the ball has fallen past the paddle."]
    pub fallen: bool,
}

#[doc = "The state of one round of the block breaker."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Board {
    #[doc = "The wall of blocks."]
    pub wall: Wall,
    #[doc = "The ball."]
    pub ball: Ball,
    #[doc = "The column the paddle sits in."]
    pub paddle: i32,
    #[doc = "Lives left."]
    pub lives: i32,
}

impl Board {
    #[doc = "A fresh round: a full wall, the ball over the middle, the paddle under it."]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            wall: Wall::full(),
            ball: Ball { column: MIDDLE, fallen: false },
            paddle: MIDDLE,
            lives: LIVES,
        }
    }

    #[doc = "One point for each row already cleared."]
    #[must_use]
    pub const fn score(&self) -> u32 {
        ROWS * cleared_columns(self.wall)
    }

    #[doc = "True when every block is cleared."]
    #[must_use]
    pub const fn won(&self) -> bool {
        !self.wall.used()
    }

    #[doc = "True when no lives are left."]
    #[must_use]
    pub const fn lost(&self) -> bool {
        self.lives <= 0
    }

    #[doc = "True when the round is over, either way."]
    #[must_use]
    pub const fn over(&self) -> bool {
        self.won() || self.lost()
    }
}

#[doc = "How many columns of the wall hold no block."]
#[must_use]
const fn cleared_columns(wall: Wall) -> u32 {
    let mut cleared = 0;
    let mut index = 0;
    while index < COLUMNS {
        cleared = count_column(wall, index, cleared);
        index += 1;
    }
    cleared
}

#[doc = "Adds one column to the count when it holds no block."]
#[must_use]
const fn count_column(wall: Wall, index: i32, cleared: u32) -> u32 {
    if wall.used_at(index) { cleared } else { cleared + 1 }
}

#[doc = "Drops the ball past the paddle."]
#[must_use]
pub const fn drop_ball(board: &Board) -> Board {
    Board { ball: Ball { column: board.ball.column, fallen: true }, ..*board }
}

#[doc = "Resolves one tap: clears the block the paddle stands on, or costs a life when the ball fell."]
#[must_use]
pub const fn settle(board: &Board) -> Board {
    if board.ball.fallen {
        lose_life(board)
    } else if board.wall.used_at(board.paddle) {
        clear_under_paddle(board)
    } else {
        *board
    }
}

#[doc = "Costs a life and puts the ball back over the middle."]
#[must_use]
const fn lose_life(board: &Board) -> Board {
    Board { lives: board.lives - 1, ball: Ball { column: MIDDLE, fallen: false }, ..*board }
}

#[doc = "Clears the block under the paddle, sends the ball on, and ends the round when the wall is gone."]
const fn clear_under_paddle(board: &Board) -> Board {
    let next = next_column(board.paddle);
    Board {
        wall: board.wall.cleared(board.paddle),
        ball: Ball { column: next, fallen: next >= COLUMNS },
        ..*board
    }
}

#[doc = "The column the ball moves to after a block clears."]
#[must_use]
pub const fn next_column(column: i32) -> i32 {
    let next = column + 1;
    if next >= COLUMNS { 0 } else { next }
}

#[doc = "Keeps a column inside the board."]
#[must_use]
pub const fn clamp(column: i32) -> i32 {
    if column < 0 {
        0
    } else if column >= COLUMNS {
        COLUMNS - 1
    } else {
        column
    }
}

#[doc = "True when `board` moved the paddle toward the ball."]
#[must_use]
pub const fn closer(board: &Board, before: &Board) -> bool {
    distance(board) < distance(before)
}

#[doc = "The column the key steps the paddle to."]
#[must_use]
pub const fn tap_key(column: i32, key: Key) -> i32 {
    if left_of_home(key) { clamp(column - 1) } else { clamp(column + 1) }
}

#[doc = "Moves the paddle one column in the direction the key points."]
#[must_use]
pub const fn tap_paddle(board: &Board, key: Key) -> Board {
    Board { paddle: tap_key(board.paddle, key), ..*board }
}

#[doc = "How far the paddle is from the ball."]
#[must_use]
pub const fn distance(board: &Board) -> i32 {
    (board.paddle - board.ball.column).abs()
}
