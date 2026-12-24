use super::Grid;

#[doc = "A column and a row."]
pub type Cell = (i32, i32);

#[doc = "One cell up, right, down and left."]
pub const WAYS: [Cell; 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

#[doc = "Something walking the maze from cell to cell."]
#[derive(Debug, Clone, Default)]
pub struct Mover {
    #[doc = "The cell it left."]
    pub cell: Cell,
    #[doc = "The way it goes, as a place in the list of ways, or none while it stands."]
    pub way: Option<usize>,
    #[doc = "Thousandths of the step to the next cell."]
    pub gone: i32,
}

impl Mover {
    pub(super) const fn at(cell: Cell) -> Self {
        Self { cell, way: None, gone: 0 }
    }

    #[doc = "Where it is, in thousandths of a cell."]
    #[must_use]
    pub fn spot(&self) -> (i32, i32) {
        let (x, y) = self.way.and_then(|way| WAYS.get(way)).copied().unwrap_or((0, 0));
        (self.cell.0 * 1000 + x * self.gone, self.cell.1 * 1000 + y * self.gone)
    }

    pub(super) fn turn_back(&mut self, grid: &Grid) {
        let Some(way) = self.way else { return };
        if self.gone > 0 {
            self.cell = grid.next(self.cell, way);
            self.gone = 1000 - self.gone;
        }
        self.way = Some(back(way));
    }

    #[doc = "Walks on and says whether a new cell was reached."]
    pub(super) fn walk(&mut self, by: i32, grid: &Grid) -> bool {
        let Some(way) = self.way else { return false };
        self.gone += by;
        if self.gone < 1000 {
            return false;
        }
        self.gone -= 1000;
        self.cell = grid.next(self.cell, way);
        true
    }

    pub(super) fn near(&self, other: &Self, reach: i32) -> bool {
        let (here, there) = (self.spot(), other.spot());
        (here.0 - there.0).abs() + (here.1 - there.1).abs() < reach
    }
}

pub(super) const fn back(way: usize) -> usize {
    (way + 2) % 4
}
