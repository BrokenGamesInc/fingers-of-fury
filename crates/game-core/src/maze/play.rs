use super::movers::{Cell, Mover};
use super::spirits::stride;
use super::{Habit, Maze, PEACH_MS, READY_MS};
use crate::Cue;
use crate::arcade::Rules;
use crate::codes::{Coded, tidy};
use crate::run::Run;
use crate::spark::Burst;

pub(super) const STEP_MS: u32 = 5;
pub(super) const STEPS_A_SECOND: i32 = 200;
const TOUCH: i32 = 650;
const RELIGHT_MS: u32 = 14_000;

impl Rules for Maze {
    fn press(&mut self, key: u8, run: &mut Run) -> Option<Cue> {
        Some(self.type_key(key, run))
    }

    fn tick(&mut self, ms: u32, run: &mut Run) -> Option<Cue> {
        let (mut cue, codes) = (None, self.codes());
        tidy(&mut self.typed, &codes);
        self.owed += ms;
        while self.owed >= STEP_MS && !self.cleared() {
            self.owed -= STEP_MS;
            cue = self.step(run).or(cue);
        }
        cue
    }

    fn unleash(&mut self, run: &mut Run) {
        for number in self.abroad() {
            self.banish(number, run);
        }
    }

    fn cleared(&self) -> bool {
        let boss = self.spirits.iter().find(|held| held.habit == Habit::Oni);
        boss.map_or_else(|| self.grid.lamps() == 0 || self.left(), |held| held.hits == 0)
    }

    fn wanted(&self) -> Option<u8> {
        self.next_key()
    }

    fn midway(&self) -> Option<u8> {
        self.typed.last().copied()
    }
}

impl Maze {
    fn left(&self) -> bool {
        self.gate && self.grid.leads_out(self.hero.cell)
    }

    fn step(&mut self, run: &mut Run) -> Option<Cue> {
        if self.ready > 0 {
            self.ready = self.ready.saturating_sub(STEP_MS);
            return None;
        }
        self.pass(STEP_MS, run);
        let eaten = self.stride(run);
        self.haunt(run);
        self.meet(run).or(eaten)
    }

    fn pass(&mut self, ms: u32, run: &Run) {
        self.clock = self.clock.wrapping_add(ms);
        self.peach = self.peach.saturating_sub(ms);
        self.relight += ms;
        if run.boss() && self.relight >= RELIGHT_MS {
            self.relight = 0;
            self.grid.relight();
        }
        self.settle_down(ms);
    }

    fn settle_down(&mut self, ms: u32) {
        let afraid = self.power > 0;
        self.power = self.power.saturating_sub(ms);
        if afraid && self.power == 0 {
            self.calm();
        }
    }

    fn stride(&mut self, run: &mut Run) -> Option<Cue> {
        if self.hero.way.is_none() {
            self.turn();
        }
        self.hero.walk(stride(run.grade()) / STEPS_A_SECOND, &self.grid).then_some(())?;
        self.turn();
        self.gather(run)
    }

    #[doc = "At the middle of a cell the hero takes the turn asked for, or goes on, or stops at a wall. In a practice round it also stops at every crossing."]
    fn turn(&mut self) {
        let here = self.hero.cell;
        if let Some(way) = self.next.filter(|way| self.grid.open(here, *way)) {
            self.hero.way = Some(way);
            self.next = None;
        } else if self.hero.way.is_some_and(|way| self.halts(here, way)) {
            (self.hero.way, self.hero.gone) = (None, 0);
        }
    }

    fn halts(&self, here: Cell, way: usize) -> bool {
        let ways = (0..4).filter(|way| self.grid.open(here, *way)).count();
        !self.grid.open(here, way) || (self.patient && ways > 2)
    }

    fn gather(&mut self, run: &mut Run) -> Option<Cue> {
        if self.hero.cell == self.grid.start() && std::mem::take(&mut self.peach) > 0 {
            return Some(self.treat(500, run));
        }
        match self.grid.take(self.hero.cell) {
            b'.' => Some(self.lamp(run)),
            b'o' => Some(self.lantern(run)),
            _ => None,
        }
    }

    fn treat(&self, points: u32, run: &mut Run) -> Cue {
        run.win(Self::on_board(self.hero.spot()), (Burst::Gift, points));
        Cue::Gift
    }

    fn lantern(&mut self, run: &mut Run) -> Cue {
        self.frighten(run);
        let cue = self.treat(50, run);
        if !run.boss() {
            self.tend(run);
        }
        cue
    }

    fn lamp(&mut self, run: &mut Run) -> Cue {
        run.record.gain(10 * run.record.multiplier());
        self.tend(run);
        Cue::Munch
    }

    #[doc = "What one lamp or lantern less on the board brings. The boss lights lanterns again, so there they bring nothing."]
    fn tend(&mut self, run: &mut Run) {
        let left = self.grid.lamps();
        self.open_gate(left, run.boss());
        if left == 0 {
            self.treat(3000, run);
        }
        run.record.rally(u32::from(left.is_multiple_of(8)), u32::from(left.is_multiple_of(8)));
    }

    #[doc = "The peach comes after a quarter of the lamps; the way out opens after half of them, or a quarter in a practice round and in the first mazes, and scatters the spirits."]
    const fn open_gate(&mut self, left: usize, boss: bool) {
        if left * 4 < self.lamps * 3 && !self.served {
            (self.served, self.peach) = (true, PEACH_MS);
        }
        let kept = if self.patient || self.slow > 1 { 3 } else { 2 };
        if left * 4 <= self.lamps * kept && !self.gate && !boss {
            (self.gate, self.clock) = (true, 0);
        }
    }

    fn meet(&mut self, run: &mut Run) -> Option<Cue> {
        let near = |held: &super::Spirit| held.wait == 0 && held.mover.near(&self.hero, TOUCH);
        let number = self.spirits.iter().position(near)?;
        if self.power == 0 {
            return Some(self.fall(run));
        }
        Some(self.banish(number, run))
    }

    fn fall(&mut self, run: &mut Run) -> Cue {
        let at = Self::on_board(self.hero.spot());
        self.hero = Mover::at(self.grid.start());
        for (number, wait) in (0..self.spirits.len()).zip((0_u32..).map(|at| at * 3_000)) {
            self.send_home(number, wait);
        }
        (self.next, self.ready, self.clock) = (None, READY_MS, 0);
        self.typed.clear();
        run.pain(at)
    }
}
