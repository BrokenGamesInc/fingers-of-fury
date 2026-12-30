use super::guide::Gaps;
use super::movers::{Cell, back};
use super::{LONG, Maze};

#[doc = "Cells the hero walks while a code is typed."]
const LEAD: i32 = 2;
#[doc = "How many steps shorter a walk has to be before the hero turns round for it."]
const REVERSAL: i32 = 10;

#[doc = "A walk the hero can still take, ordered by its length."]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Route {
    pub(super) cost: i32,
    pub(super) far: i32,
    pub(super) cell: Cell,
    pub(super) straight: bool,
    pub(super) first: usize,
}

const fn turned(far: i32, cell: Cell, first: usize) -> Route {
    Route { cost: far, far, cell, straight: false, first }
}

#[doc = "The cells ahead of the hero with the steps to each."]
struct Lane {
    way: usize,
    cells: Vec<(Cell, i32)>,
}

impl Lane {
    fn straight(&self) -> impl Iterator<Item = Route> {
        let way = self.way;
        self.cells
            .iter()
            .map(move |(cell, far)| Route { straight: true, ..turned(*far, *cell, way) })
    }

    #[doc = "The cells some steps on, or the last one when the lane is shorter than that."]
    fn from(&self, lead: i32) -> impl Iterator<Item = (Cell, i32)> {
        let last = self.cells.last().map_or(0, |(_, far)| *far);
        self.cells.iter().copied().filter(move |(_, far)| *far >= lead.min(last))
    }
}

impl Maze {
    #[doc = "The cell the hero can next turn in."]
    pub(super) fn standing(&self) -> Cell {
        match self.hero.way {
            Some(way) if self.hero.gone > 0 => self.grid.next(self.hero.cell, way),
            _ => self.hero.cell,
        }
    }

    #[doc = "The turns the hero can still make, and the walk straight on."]
    pub(super) fn starts(&self, dangers: &Gaps) -> Vec<Route> {
        let from = self.standing();
        let Some(way) = self.hero.way else {
            return self.sides(from).map(|(way, cell)| turned(1, cell, way)).collect();
        };
        let lane = self.lane((from, way), dangers);
        let sides = (0..4).filter(|side| *side != way && self.typable(*side));
        let turns = sides.filter_map(|side| self.branch(&lane, side));
        lane.straight().chain(turns).collect()
    }

    #[doc = "The cells straight on, up to a wall or to the first one a spirit gets to before the hero."]
    fn lane(&self, (from, way): (Cell, usize), dangers: &Gaps) -> Lane {
        let next = |cell: &Cell| self.grid.open(*cell, way).then(|| self.grid.next(*cell, way));
        let cells = std::iter::successors(Some(from), next).zip(0..LONG);
        let free = cells.take_while(|(cell, far)| *far == 0 || self.safe((*cell, *far), dangers));
        Lane { way, cells: free.collect() }
    }

    #[doc = "Where a turn typed now would be taken: the first opening the hero has not yet passed by then."]
    fn branch(&self, lane: &Lane, side: usize) -> Option<Route> {
        let round = side == back(lane.way);
        let lead = self.lead(side, round);
        let opens = |cell: Cell| round || self.grid.open(cell, side);
        let (cell, far) = lane.from(lead).find(|(cell, _)| opens(*cell))?;
        let route = turned(far.max(lead) + 1, self.grid.next(cell, side), side);
        Some(Route { cost: route.cost + if round { REVERSAL } else { 0 }, ..route })
    }

    fn lead(&self, side: usize, round: bool) -> i32 {
        let under_way = self.next == Some(side) || !self.typed.is_empty();
        if under_way {
            return 0;
        }
        if round { 1 } else { LEAD }
    }

    fn typable(&self, side: usize) -> bool {
        let code = self.turns.get(side);
        self.next == Some(side) || code.is_some_and(|code| code.starts_with(&self.typed))
    }

    fn sides(&self, cell: Cell) -> impl Iterator<Item = (usize, Cell)> {
        let open = (0..4).filter(move |way| self.grid.open(cell, *way));
        open.map(move |way| (way, self.grid.next(cell, way)))
    }

    #[doc = "One step on along a walk; the walk straight on is laid out from the start."]
    pub(super) fn onward(&self, route: &Route) -> Vec<Route> {
        if route.straight {
            return Vec::new();
        }
        let sides = self.sides(route.cell);
        let on = |cell| Route { cost: route.cost + 1, far: route.far + 1, cell, ..route.clone() };
        sides.map(|(_, cell)| on(cell)).collect()
    }
}
