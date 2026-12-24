use super::movers::Cell;
use super::routes::Route;
use super::{Habit, Maze, Spirit};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

const CALM_MS: u32 = 900;
const MARGIN: i32 = 130;

pub(super) type Gaps = BTreeMap<Cell, i32>;

impl Maze {
    #[doc = "How many steps away the nearest danger is from each cell."]
    fn dangers(&self) -> Gaps {
        if self.power > CALM_MS {
            return Gaps::new();
        }
        let out = self.spirits.iter().filter(|held| held.wait < CALM_MS);
        let cells: Vec<Cell> = out.map(|held| held.mover.cell).collect();
        self.grid.steps_to(&cells)
    }

    fn prized(&self, cell: Cell) -> bool {
        let boss = self.spirits.iter().find(|held| held.habit == Habit::Oni);
        match boss {
            Some(boss) => self.prey(boss, cell),
            None if self.gate => self.grid.leads_out(cell),
            None => matches!(self.grid.mark(cell), b'.' | b'o'),
        }
    }

    fn prey(&self, boss: &Spirit, cell: Cell) -> bool {
        if self.power > 0 { boss.mover.cell == cell } else { self.grid.mark(cell) == b'o' }
    }

    #[doc = "The next turn of the shortest safe walk to a lamp, or to the place furthest from danger."]
    #[must_use]
    pub fn advice(&self) -> Option<usize> {
        let dangers = self.dangers();
        let goal = Walks::new(self, &dangers).find(|route| self.prized(route.cell));
        goal.or_else(|| self.refuge(&dangers)).map(|route| route.first)
    }

    fn refuge(&self, dangers: &Gaps) -> Option<Route> {
        let slack = |route: &Route| Reverse(self.slack(route, dangers));
        let safe = Walks::new(self, dangers).min_by_key(slack);
        safe.or_else(|| self.starts(dangers).into_iter().rev().min_by_key(slack))
    }

    #[doc = "A cell so many steps off is safe when the hero is well through it before a spirit gets there."]
    pub(super) fn safe(&self, (cell, far): (Cell, i32), dangers: &Gaps) -> bool {
        dangers.get(&cell).is_none_or(|gap| *gap * 100 > far * self.share + MARGIN)
    }

    #[doc = "The hundredths of a step a spirit still has to go when the hero is there; a walk straight on is worth less, for it can end in a trap."]
    fn slack(&self, route: &Route, dangers: &Gaps) -> i32 {
        let gap = dangers.get(&route.cell).copied().unwrap_or(0);
        gap * 100 - route.far * self.share - if route.straight { 200 } else { 0 }
    }
}

#[doc = "The safe walks from where the hero is, the cheapest first."]
struct Walks<'a> {
    maze: &'a Maze,
    dangers: &'a Gaps,
    open: BTreeSet<Route>,
    seen: BTreeSet<(Cell, bool)>,
}

impl<'a> Walks<'a> {
    fn new(maze: &'a Maze, dangers: &'a Gaps) -> Self {
        let open = maze.starts(dangers).into_iter().collect();
        Self { maze, dangers, open, seen: BTreeSet::new() }
    }
}

impl Iterator for Walks<'_> {
    type Item = Route;

    fn next(&mut self) -> Option<Route> {
        let Self { maze, dangers, open, seen } = self;
        let safe = |held: &Route| maze.safe((held.cell, held.far), dangers);
        let fresh = |held: &Route| safe(held) && seen.insert((held.cell, held.straight));
        let route = std::iter::from_fn(|| open.pop_first()).find(fresh)?;
        open.extend(maze.onward(&route));
        Some(route)
    }
}
