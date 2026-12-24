use super::grid::CORNERS;
use super::movers::{Cell, Mover, WAYS, back};
use super::play::{STEP_MS, STEPS_A_SECOND};
use super::{Grid, HIGH, LONG, Maze, length_of};
use crate::Mode;
use crate::rng::Rng;
use crate::run::Run;
use std::collections::BTreeMap;

const SCATTER_MS: u32 = 6_000;
const HUNT_MS: u32 = 17_000;
const SHY: i32 = 5;

#[doc = "How a spirit hunts."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Habit {
    #[doc = "Goes straight for the hero."]
    Hunter,
    #[doc = "Goes for the place ahead of the hero."]
    Ambusher,
    #[doc = "Goes where it likes."]
    Drifter,
    #[doc = "Hunts from afar and turns away when it comes near."]
    Shy,
    #[doc = "The boss: a hunter that takes several hits."]
    Oni,
}

#[doc = "One spirit of the maze."]
#[derive(Debug, Clone)]
pub struct Spirit {
    #[doc = "Where it walks."]
    pub mover: Mover,
    #[doc = "How it hunts."]
    pub habit: Habit,
    #[doc = "The code that banishes it while it is afraid."]
    pub code: Vec<u8>,
    #[doc = "Hits it still takes."]
    pub hits: u32,
    #[doc = "Milliseconds it still waits in its house."]
    pub wait: u32,
}

const HABITS: [Habit; 4] = [Habit::Hunter, Habit::Drifter, Habit::Ambusher, Habit::Shy];

const fn spirit(habit: Habit, home: Cell, wait: u32) -> Spirit {
    Spirit { mover: Mover::at(home), habit, code: Vec::new(), hits: 1, wait }
}

fn pack(home: Cell) -> impl Iterator<Item = Spirit> {
    let waits = (0_u32..).map(|at| at * 3_500);
    HABITS.into_iter().zip(waits).map(move |(habit, wait)| spirit(habit, home, wait))
}

#[doc = "The spirits of a wave. A practice round has none, so that a beginner learns to steer in peace."]
pub(super) fn crowd(run: &Run, grid: &Grid) -> Vec<Spirit> {
    if run.mode == Mode::Spar { Vec::new() } else { hunters(run, grid) }
}

fn hunters(run: &Run, grid: &Grid) -> Vec<Spirit> {
    let (home, grade) = (grid.house(), run.grade());
    let count = [2, 4, 9].into_iter().filter(|from| grade >= *from).count() + 1;
    if !run.boss() {
        return pack(home).take(count).collect();
    }
    let hits = u32::try_from(grade / 4).unwrap_or(0) + if length_of(run) > 1 { 1 } else { 2 };
    let boss = Spirit { hits, ..spirit(Habit::Oni, home, 0) };
    std::iter::once(boss).chain(pack(home).skip(1).take(count / 2)).collect()
}

const fn apart(a: Cell, b: Cell) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

impl Maze {
    const fn scattered(&self) -> bool {
        self.clock % (SCATTER_MS + HUNT_MS) < SCATTER_MS
    }

    fn goal_of(&self, number: usize, rng: &mut Rng) -> Cell {
        let Some(held) = self.spirits.get(number) else { return (0, 0) };
        let near = apart(held.mover.cell, self.hero.cell) <= SHY;
        let shies = self.scattered() || (held.habit == Habit::Shy && near);
        if shies && held.habit != Habit::Oni {
            return CORNERS.get(number).copied().unwrap_or((0, 0));
        }
        self.prey_of(held.habit, rng)
    }

    fn prey_of(&self, habit: Habit, rng: &mut Rng) -> Cell {
        match habit {
            Habit::Ambusher => self.ahead(4),
            Habit::Drifter => somewhere(rng),
            _ => self.hero.cell,
        }
    }

    fn ahead(&self, cells: i32) -> Cell {
        let way = self.hero.way.and_then(|way| WAYS.get(way)).copied().unwrap_or((0, 0));
        (self.hero.cell.0 + way.0 * cells, self.hero.cell.1 + way.1 * cells)
    }

    pub(super) fn haunt(&mut self, run: &mut Run) {
        for number in 0..self.spirits.len() {
            self.drift(number, run);
        }
    }

    fn drift(&mut self, number: usize, run: &mut Run) {
        let goal = self.goal_of(number, &mut run.rng);
        let (away, keen) = (self.power > 0, self.hero.way.is_none());
        let still = !(self.clock / STEP_MS).is_multiple_of(self.slow.unsigned_abs());
        let hunt = Hunt { goal, away, keen, still, grade: run.grade() };
        if let Some(held) = self.spirits.get_mut(number) {
            held.roam(&hunt, &self.grid);
        }
    }

    pub(super) fn send_home(&mut self, number: usize, wait: u32) {
        let home = self.grid.house();
        if let Some(held) = self.spirits.get_mut(number) {
            held.mover = Mover::at(home);
            held.wait = wait;
            held.code.clear();
        }
    }
}

fn somewhere(rng: &mut Rng) -> Cell {
    let long = usize::try_from(LONG).unwrap_or(1);
    let place = i32::try_from(rng.below(long * usize::try_from(HIGH).unwrap_or(1))).unwrap_or(0);
    (place % LONG, place / LONG)
}

#[doc = "How fast the hero walks, in thousandths of a cell a second."]
pub(super) const fn stride(grade: i32) -> i32 {
    2_300 + 110 * grade
}

#[doc = "How fast a spirit is, as a percentage of the hero."]
pub(super) const fn share(grade: i32) -> i32 {
    14 + 16 * grade / 7
}

const fn pace(habit: Habit, afraid: bool, grade: i32) -> i32 {
    let share = match (habit, afraid) {
        (_, true) => 20,
        (Habit::Oni, false) => share(grade) + 4,
        _ => share(grade),
    };
    stride(grade) * share / 100
}

#[doc = "What a spirit is after: a place to go to, or to get away from. It stands still for some steps where a turn takes several keys."]
struct Hunt {
    goal: Cell,
    away: bool,
    keen: bool,
    still: bool,
    grade: i32,
}

impl Hunt {
    const fn stride(&self, habit: Habit) -> i32 {
        if self.still { 0 } else { pace(habit, self.away, self.grade) / STEPS_A_SECOND }
    }

    #[doc = "How good a cell is, the smaller the better."]
    fn rate(&self, cell: Cell, steps: &BTreeMap<Cell, i32>) -> i32 {
        let gap = steps.get(&cell).copied().unwrap_or_else(|| 100 + apart(cell, self.goal));
        if self.away { -gap } else { gap }
    }
}

impl Spirit {
    fn roam(&mut self, hunt: &Hunt, grid: &Grid) {
        if self.wait > 0 {
            self.wait = self.wait.saturating_sub(STEP_MS);
            return;
        }
        if self.mover.walk(hunt.stride(self.habit), grid) || self.mover.way.is_none() {
            self.mover.way = choose(&self.mover, grid, hunt);
        }
    }
}

#[doc = "A spirit takes the turn that looks nearest, which a wall can fool; only a hero who stands still is always found."]
fn choose(mover: &Mover, grid: &Grid, hunt: &Hunt) -> Option<usize> {
    let came = mover.way.map(back);
    let open = |way: &usize| grid.open(mover.cell, *way);
    let steps = if hunt.keen { grid.steps_to(&[hunt.goal]) } else { BTreeMap::new() };
    let rate = |way: &usize| hunt.rate(grid.next(mover.cell, *way), &steps);
    let on = (0..4).filter(open).filter(|way| Some(*way) != came).min_by_key(rate);
    on.or_else(|| came.filter(open))
}
