#![doc = "The board a frame draws, in board units: the wall, the paddle and the ball on it."]

use game_core::{Board, Lesson, Wall};

#[doc = "One point of the window, in the pixels the API counts."]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Spot {
    #[doc = "How far across the window the point sits."]
    pub x: f32,
    #[doc = "How far down the window the point sits."]
    pub y: f32,
}

#[doc = "The span of the window, one count per side."]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Span {
    #[doc = "How many pixels the window is wide."]
    pub wide: f32,
    #[doc = "How many pixels the window is tall."]
    pub tall: f32,
}

#[doc = "The board one frame draws."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct View {
    #[doc = "The wall of blocks the round stands on."]
    pub wall: Wall,
    #[doc = "The column the paddle sits in."]
    pub paddle: i32,
    #[doc = "The column the ball is over."]
    pub ball: i32,
    #[doc = "True once the ball has fallen past the paddle."]
    pub fallen: bool,
    #[doc = "The lives the round still holds."]
    pub lives: i32,
}

#[doc = "The board a lesson draws as."]
#[must_use]
pub(crate) const fn view_of(lesson: &Lesson) -> View {
    board_of(&lesson.board)
}

#[doc = "The board a `Board` draws as."]
#[must_use]
pub(crate) const fn board_of(board: &Board) -> View {
    View {
        wall: board.wall,
        paddle: board.paddle,
        ball: board.ball.column,
        fallen: board.ball.fallen,
        lives: board.lives,
    }
}

#[doc = "True when the block one column of the wall still stands."]
#[must_use]
pub(crate) const fn standing(wall: Wall, column: i32) -> bool {
    match column {
        0 => wall.used_at(0),
        1 => wall.used_at(1),
        2 => wall.used_at(2),
        3 => wall.used_at(3),
        _ => standing_late(wall, column),
    }
}

#[doc = "True for the columns the first match leaves out."]
#[must_use]
const fn standing_late(wall: Wall, column: i32) -> bool {
    match column {
        4 => wall.used_at(4),
        5 => wall.used_at(5),
        _ => wall.used_at(6),
    }
}

#[doc = "The seven columns of the wall, said as true where a block still stands."]
#[must_use]
pub(crate) const fn stood(wall: Wall) -> [bool; 7] {
    let first = [standing(wall, 0), standing(wall, 1), standing(wall, 2), standing(wall, 3)];
    let last = [standing(wall, 4), standing(wall, 5), standing(wall, 6)];
    [first[0], first[1], first[2], first[3], last[0], last[1], last[2]]
}

#[doc = "Where one point of the window sits on the board, in cells, the board square and in the middle."]
#[must_use]
pub(crate) fn point_of(spot: Spot, span: Span) -> (f32, f32) {
    let side = span.wide.min(span.tall);
    if side <= 0.0 {
        return (-1.0, -1.0);
    }
    let cells = crate::shapes::cells_of();
    let across = (spot.x - (span.wide - side) / 2.0) / side * cells;
    let down = (spot.y - (span.tall - side) / 2.0) / side * cells;
    (across, cells - down)
}
