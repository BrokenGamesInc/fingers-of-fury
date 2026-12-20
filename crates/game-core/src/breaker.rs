use crate::Key;

#[doc = "True when the key sits left of the middle of its row, so it steps the paddle left."]
#[must_use]
pub const fn left_of_home(key: Key) -> bool {
    matches!(key, Key::A | Key::S | Key::D | Key::F | Key::G | Key::Q | Key::W | Key::E | Key::R)
        || matches!(key, Key::Z | Key::X | Key::C | Key::V)
}

#[doc = "True when the key steps the paddle left, which is what sits left of home on the board."]
#[must_use]
pub const fn steps_left(key: Key) -> bool {
    left_of_home(key)
}

#[doc = "True when the key steps the paddle right, which is what sits right of home on the board."]
#[must_use]
pub const fn steps_right(key: Key) -> bool {
    !left_of_home(key)
}

#[doc = "The number of columns the board is divided into."]
pub const COLUMNS: i32 = 7;

#[doc = "The number of rows of blocks in the wall."]
pub const ROWS: u32 = 3;

#[doc = "The lives a board starts with."]
pub const LIVES: i32 = 3;

#[doc = "The middle column of the board."]
pub const MIDDLE: i32 = COLUMNS / 2;

#[doc = "One column of the board: one bit per row still standing."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Column(pub u8);

impl Column {
    #[doc = "True when the column still holds a block."]
    #[must_use]
    pub const fn used(&self) -> bool {
        self.0 != 0
    }

    #[doc = "The column with every block cleared."]
    #[must_use]
    pub const fn empty() -> Self {
        Self(0)
    }

    #[doc = "The column with every block in place."]
    #[must_use]
    pub const fn full() -> Self {
        Self((1 << ROWS) - 1)
    }
}

#[doc = "The wall of blocks: one column per board column."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Wall(pub [Column; 7]);

impl Wall {
    #[doc = "A wall with every block in place."]
    #[must_use]
    pub const fn full() -> Self {
        Self([Column::full(); 7])
    }

    #[doc = "An empty wall."]
    #[must_use]
    pub const fn empty() -> Self {
        Self([Column::empty(); 7])
    }

    #[doc = "The column at `column`, or an empty column when it is off the board."]
    #[must_use]
    pub const fn at(&self, column: i32) -> Column {
        if column < 0 || column >= COLUMNS {
            return Column::empty();
        }
        if column <= 3 {
            return self.at_left(column);
        }
        self.at_right(column)
    }

    #[doc = "The column of the left half of the wall."]
    #[must_use]
    const fn at_left(self, column: i32) -> Column {
        match column {
            0 => self.0[0],
            1 => self.0[1],
            2 => self.0[2],
            _ => self.0[3],
        }
    }

    #[doc = "The column of the right half of the wall."]
    #[must_use]
    const fn at_right(self, column: i32) -> Column {
        match column {
            4 => self.0[4],
            5 => self.0[5],
            _ => self.0[6],
        }
    }

    #[doc = "True when any column still holds a block."]
    #[must_use]
    pub const fn used(&self) -> bool {
        self.0[0].used()
            || self.0[1].used()
            || self.0[2].used()
            || self.0[3].used()
            || self.0[4].used()
            || self.0[5].used()
            || self.0[6].used()
    }

    #[doc = "True when the column still holds a block."]
    #[must_use]
    pub const fn used_at(&self, column: i32) -> bool {
        self.at(column).used()
    }

    #[doc = "A wall with the first `count` columns standing and the rest cleared."]
    #[must_use]
    pub const fn standing(count: i32) -> Self {
        let mut wall = Self::full();
        let mut index = count;
        while index < COLUMNS {
            wall = wall.cleared(index);
            index += 1;
        }
        wall
    }

    #[doc = "The column cleared of every block."]
    #[must_use]
    pub const fn cleared(&self, column: i32) -> Self {
        match column {
            0..=2 => self.cleared_left(column),
            3..=6 => self.cleared_right(column),
            _ => *self,
        }
    }

    #[doc = "Clears a column in the left half of the wall."]
    #[must_use]
    const fn cleared_left(self, column: i32) -> Self {
        let [first, second, third, fourth, fifth, sixth, seventh] = self.0;
        match column {
            0 => Self([Column::empty(), second, third, fourth, fifth, sixth, seventh]),
            1 => Self([first, Column::empty(), third, fourth, fifth, sixth, seventh]),
            _ => Self([first, second, Column::empty(), fourth, fifth, sixth, seventh]),
        }
    }

    #[doc = "Clears a column in the right half of the wall."]
    #[must_use]
    const fn cleared_right(self, column: i32) -> Self {
        let [first, second, third, fourth, fifth, sixth, seventh] = self.0;
        match column {
            3 => Self([first, second, third, Column::empty(), fifth, sixth, seventh]),
            4 => Self([first, second, third, fourth, Column::empty(), sixth, seventh]),
            5 => Self([first, second, third, fourth, fifth, Column::empty(), seventh]),
            _ => Self([first, second, third, fourth, fifth, sixth, Column::empty()]),
        }
    }
}
