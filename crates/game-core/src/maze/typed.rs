use super::movers::back;
use super::{HIGH, Habit, Maze};
use crate::Cue;
use crate::codes::{Coded, fresh, shown};
use crate::run::Run;
use crate::spark::{Burst, Spot};

#[doc = "The width of a cell in pixels, which is the board's thousandths of a pixel in a thousandth of a cell."]
const CELL: i32 = 14;
const LEFT: i32 = 20_000;
const TOP: i32 = 46_000;
const HOME_MS: u32 = 5_000;
const BOSS_MS: u32 = 2_500;

impl Coded for Maze {
    #[doc = "The four turns, then the spirits."]
    fn codes(&self) -> Vec<Vec<u8>> {
        let dealt = self.dealt().into_iter().enumerate();
        dealt.map(|(at, code)| if self.hides(at) { shown(&[]) } else { code }).collect()
    }

    fn buffer(&mut self) -> &mut Vec<u8> {
        &mut self.typed
    }

    fn reach(&mut self, at: usize, run: &mut Run) -> Cue {
        match at.checked_sub(4) {
            None => self.steer(at, run),
            Some(number) => self.banish(number, run),
        }
    }
}

impl Maze {
    #[doc = "Where a spot in thousandths of a cell is on the board."]
    #[must_use]
    pub const fn on_board(spot: (i32, i32)) -> Spot {
        (LEFT + spot.0 * CELL, TOP + spot.1 * CELL)
    }

    #[doc = "True when a turn is labelled and can be typed: it leads somewhere on the board, or is half typed already. The side gates are in the middle row."]
    #[must_use]
    pub fn shows(&self, way: usize) -> bool {
        let from = self.standing();
        let to = self.grid.next(from, way);
        let through = (to.0 - from.0).abs() > 1;
        let inside = (0..HIGH).contains(&to.1) && (!through || to.1 == HIGH / 2);
        let begun = !self.typed.is_empty();
        inside || (begun && self.turns.get(way).is_some_and(|code| code.starts_with(&self.typed)))
    }

    #[doc = "True for a place in the code list that is a turn out of sight."]
    fn hides(&self, at: usize) -> bool {
        at < self.turns.len() && !self.shows(at)
    }

    #[doc = "Every code dealt, shown or not: a new code must stay apart from all of them."]
    pub(super) fn dealt(&self) -> Vec<Vec<u8>> {
        let spirits = self.spirits.iter().map(|held| shown(&held.code));
        self.turns.iter().map(|code| shown(code)).chain(spirits).collect()
    }

    fn steer(&mut self, way: usize, run: &mut Run) -> Cue {
        run.record.rally(1, 0);
        self.next = Some(way).filter(|way| self.hero.way != Some(back(*way)));
        if self.next.is_none() {
            self.hero.turn_back(&self.grid);
        }
        self.retitle(way, run);
        Cue::Good
    }

    #[doc = "The spirits out of their house."]
    pub(super) fn abroad(&self) -> Vec<usize> {
        let out = (0..).zip(&self.spirits).filter(|(_, held)| held.wait == 0);
        out.map(|(number, _)| number).collect()
    }

    pub(super) fn banish(&mut self, number: usize, run: &mut Run) -> Cue {
        let Some(held) = self.spirits.get_mut(number) else { return Cue::Good };
        held.hits = held.hits.saturating_sub(1);
        let (spot, boss, left) = (held.mover.spot(), held.habit == Habit::Oni, held.hits);
        self.caught = (self.caught + 1).min(4);
        let worth = if boss { 500 } else { 100 << self.caught };
        run.win(Self::on_board(spot), (Burst::Down, worth));
        run.record.rally(3, 3);
        self.retreat(number, (boss, left))
    }

    fn retreat(&mut self, number: usize, (boss, left): (bool, u32)) -> Cue {
        if !boss {
            self.revive(number);
        } else if left > 0 {
            self.recover(number);
        }
        Cue::Knockout
    }

    fn revive(&mut self, number: usize) {
        self.send_home(number, HOME_MS);
        if let Some(held) = self.spirits.get_mut(number) {
            held.hits = 1;
        }
    }

    #[doc = "One lantern gives one hit on the boss."]
    fn recover(&mut self, number: usize) {
        self.send_home(number, BOSS_MS);
        self.power = 0;
        self.calm();
    }

    fn name(&mut self, number: usize, run: &mut Run) {
        if run.keys().len() < 6 {
            return;
        }
        let length = self.turns.first().map_or(1, Vec::len) + 1;
        let code = fresh(run, length, &self.dealt());
        if let Some(held) = self.spirits.get_mut(number) {
            held.code = code;
        }
    }

    pub(super) fn frighten(&mut self, run: &mut Run) {
        self.power = u32::try_from(7_500 - 250 * run.grade()).unwrap_or(4_000);
        self.caught = 0;
        for number in self.abroad() {
            self.name(number, run);
        }
    }

    pub(super) fn calm(&mut self) {
        for held in &mut self.spirits {
            held.code.clear();
        }
    }

    pub(super) fn next_key(&self) -> Option<u8> {
        let codes = self.codes();
        let on = |code: &&Vec<u8>| code.first() != Some(&0) && code.starts_with(&self.typed);
        let turn = self.advice().filter(|way| self.heading() != Some(*way));
        let turn = turn.and_then(|way| codes.get(way));
        let prey = codes.iter().skip(4).find(on);
        let going = codes.iter().find(on).filter(|_| !self.typed.is_empty());
        let code = turn.filter(on).or(prey).or(going)?;
        code.get(self.typed.len()).copied()
    }

    fn heading(&self) -> Option<usize> {
        self.next.or(self.hero.way)
    }
}
