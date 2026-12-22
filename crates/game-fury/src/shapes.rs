#![doc = "Where each thing on the board sits, in cells, before the window scales it."]

#[doc = "How many cells the board holds across."]
const COLUMNS: i32 = 7;

#[doc = "How many cells the board holds across, as a float the fit can scale by."]
#[must_use]
pub(crate) const fn cells_of() -> f32 {
    match COLUMNS {
        7 => 7.0,
        _ => 0.0,
    }
}

#[doc = "How many rows of blocks the wall holds, as a count."]
pub(crate) const ROWS: usize = 3;

#[doc = "How tall one row of the wall is, in cells."]
pub(crate) const ROW_HEIGHT: f32 = 0.4;

#[doc = "How far the wall sits above the floor, in cells."]
pub(crate) const TOP: f32 = 4.65;

#[doc = "How tall the paddle is, in cells."]
pub(crate) const PAD: f32 = 0.3;

#[doc = "How wide the paddle is, in cells."]
pub(crate) const WIDE: f32 = 0.8;

#[doc = "How wide the ball is, in cells."]
pub(crate) const ROUND: f32 = 0.3;

#[doc = "One box of the board: where it sits and how big it is, in cells."]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Spot {
    #[doc = "Where the box sits across, in cells."]
    pub across: f32,
    #[doc = "How high above the floor the box sits, in cells."]
    pub high: f32,
    #[doc = "How wide the box is, in cells."]
    pub wide: f32,
    #[doc = "How tall the box is, in cells."]
    pub tall: f32,
    #[doc = "The colour the box is filled with."]
    pub tint: [f32; 4],
}

#[doc = "The cell one column of the board sits in, as a float."]
#[must_use]
pub(crate) const fn cell_of(column: i32) -> f32 {
    match column {
        0 => 0.0,
        1 => 1.0,
        2 => 2.0,
        3 => 3.0,
        _ => cell_late(column),
    }
}

#[doc = "The cell of the columns the first match leaves out."]
#[must_use]
const fn cell_late(column: i32) -> f32 {
    match column {
        4 => 4.0,
        5 => 5.0,
        _ => 6.0,
    }
}

#[doc = "The box the paddle sits in, in the column the board puts it."]
#[must_use]
pub(crate) const fn pad_spot(column: i32) -> Spot {
    let across = cell_of(column) + (1.0 - WIDE) / 2.0;
    Spot { across, high: 3.7, wide: WIDE, tall: PAD, tint: crate::colours::PADDLE }
}

#[doc = "The box the ball sits in, above the column the board puts it."]
#[must_use]
pub(crate) const fn ball_spot(column: i32) -> Spot {
    let across = cell_of(column) + (1.0 - ROUND) / 2.0;
    let high = 4.1;
    Spot { across, high, wide: ROUND, tall: ROUND, tint: crate::colours::BALL }
}

#[doc = "The box one column of one row of the wall holds."]
#[must_use]
const fn block_at(column: i32, high: f32) -> Spot {
    Spot {
        across: cell_of(column),
        high,
        wide: 0.94,
        tall: ROW_HEIGHT,
        tint: crate::colours::BLOCK,
    }
}

#[doc = "The seven boxes one row of the wall holds."]
#[must_use]
pub(crate) const fn row_spots(row: usize) -> [Spot; 7] {
    let high = TOP + step_of(row);
    let first = [block_at(0, high), block_at(1, high), block_at(2, high), block_at(3, high)];
    let last = [block_at(4, high), block_at(5, high), block_at(6, high)];
    [first[0], first[1], first[2], first[3], last[0], last[1], last[2]]
}

#[doc = "How far up one row of the wall sits, in cells."]
#[must_use]
const fn step_of(row: usize) -> f32 {
    match row {
        0 => 0.0,
        1 => 0.45,
        _ => 0.9,
    }
}
