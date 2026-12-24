use super::movers::{Cell, WAYS};
use crate::data::text;
use crate::run::Run;
use std::collections::{BTreeMap, VecDeque};

#[doc = "Cells in a row."]
pub const LONG: i32 = 21;
#[doc = "Rows of cells."]
pub const HIGH: i32 = 9;
const LAYOUTS: usize = 6;

#[doc = "The maze: a hash is a wall, a dot a lamp, an o a lantern, a dash the house of the spirits."]
#[derive(Debug, Clone, Default)]
pub struct Grid {
    #[doc = "The marks, row by row."]
    pub cells: Vec<u8>,
}

impl Grid {
    pub(super) fn new(run: &Run) -> Self {
        let wave = usize::try_from(run.wave).unwrap_or(0);
        let number = (run.level() / 2 + wave) % LAYOUTS;
        let rows = text(&format!("maze{number}")).split('/');
        Self { cells: rows.flat_map(mirrored).collect() }
    }

    fn place((x, y): Cell) -> Option<usize> {
        let inside = (0..LONG).contains(&x) && (0..HIGH).contains(&y);
        usize::try_from(y * LONG + x).ok().filter(|_| inside)
    }

    #[doc = "The mark of a cell; everything outside is wall."]
    #[must_use]
    pub fn mark(&self, cell: Cell) -> u8 {
        Self::place(cell).and_then(|place| self.cells.get(place)).copied().unwrap_or(b'#')
    }

    #[doc = "The cell one step on, through the side gates as well."]
    #[must_use]
    pub fn next(&self, cell: Cell, way: usize) -> Cell {
        let (x, y) = WAYS.get(way).copied().unwrap_or((0, 0));
        ((cell.0 + x).rem_euclid(LONG), cell.1 + y)
    }

    #[doc = "True when the way from a cell is free."]
    #[must_use]
    pub fn open(&self, cell: Cell, way: usize) -> bool {
        self.mark(self.next(cell, way)) != b'#' && Self::stays_in(cell, way)
    }

    #[doc = "The side gates open only in the middle row."]
    const fn stays_in(cell: Cell, way: usize) -> bool {
        let leaves = (cell.0 == 0 && way == 3) || (cell.0 == LONG - 1 && way == 1);
        !leaves || cell.1 == HIGH / 2
    }

    #[doc = "How many steps each cell is from the nearest of some goals, or nothing for a cell cut off from them."]
    pub(super) fn steps_to(&self, goals: &[Cell]) -> BTreeMap<Cell, i32> {
        let mut seen: BTreeMap<Cell, i32> = goals.iter().map(|goal| (*goal, 0)).collect();
        let mut queue: VecDeque<Cell> = goals.iter().copied().collect();
        while let Some(cell) = queue.pop_front() {
            let fresh = self.unseen(cell, &seen);
            queue.extend(fresh.keys());
            seen.extend(fresh);
        }
        seen
    }

    fn unseen(&self, cell: Cell, seen: &BTreeMap<Cell, i32>) -> BTreeMap<Cell, i32> {
        let far = seen.get(&cell).copied().unwrap_or(0) + 1;
        let fresh = self.beside(cell).filter(|next| !seen.contains_key(next));
        fresh.map(|next| (next, far)).collect()
    }

    fn beside(&self, cell: Cell) -> impl Iterator<Item = Cell> {
        (0..4).filter(move |way| self.open(cell, *way)).map(move |way| self.next(cell, way))
    }

    fn put(&mut self, cell: Cell, mark: u8) {
        if let Some(held) = Self::place(cell).and_then(|place| self.cells.get_mut(place)) {
            *held = mark;
        }
    }

    pub(super) fn take(&mut self, cell: Cell) -> u8 {
        let mark = self.mark(cell);
        if matches!(mark, b'.' | b'o') {
            self.put(cell, b' ');
        }
        mark
    }

    pub(super) fn lamps(&self) -> usize {
        self.cells.iter().filter(|mark| matches!(**mark, b'.' | b'o')).count()
    }

    pub(super) fn start(&self) -> Cell {
        self.find(b'S').unwrap_or((LONG / 2, HIGH - 1))
    }

    pub(super) fn house(&self) -> Cell {
        self.find(b'-').unwrap_or((LONG / 2, 2))
    }

    #[doc = "True on every cell of the house, all of which light up as the way out."]
    pub(super) fn leads_out(&self, cell: Cell) -> bool {
        self.mark(cell) == b'-'
    }

    fn find(&self, mark: u8) -> Option<Cell> {
        let place = self.cells.iter().position(|held| *held == mark)?;
        let place = i32::try_from(place).ok()?;
        Some((place % LONG, place / LONG))
    }

    #[doc = "Lights the four corner lanterns again, for the boss."]
    pub(super) fn relight(&mut self) {
        for cell in CORNERS {
            self.put(cell, b'o');
        }
    }
}

pub(super) const CORNERS: [Cell; 4] = [(0, 0), (LONG - 1, 0), (LONG - 1, HIGH - 1), (0, HIGH - 1)];

fn mirrored(half: &str) -> Vec<u8> {
    let left = half.bytes();
    left.chain(half.bytes().rev().skip(1)).collect()
}
