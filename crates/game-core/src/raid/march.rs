use super::{Clock, LINE, Mood, Raid, Raider, Rank};
use crate::Cue;
use crate::codes::{Coded, fresh, length_for};
use crate::data::text;
use crate::run::Run;
use crate::spark::Spot;

pub(super) const ORIGIN: Spot = (64_000, 50_000);
const APART: Spot = (27_000, 16_000);
const STEP: i32 = 5_000;
const DOWN: i32 = 7_000;
const EDGES: (i32, i32) = (14_000, 306_000);
const LAYOUTS: usize = 12;

const fn rank_of(mark: u8) -> Rank {
    match mark {
        b'c' => Rank::Crow,
        b'o' => Rank::Oni,
        _ => Rank::Kite,
    }
}

pub(super) fn raider(home: (i32, i32), rank: Rank) -> Raider {
    let hits = if rank == Rank::Oni { 2 } else { 1 };
    Raider { home, at: ORIGIN, code: Vec::new(), rank, mood: Mood::Marching, hits }
}

pub(super) fn ranks(run: &Run) -> Vec<Raider> {
    let number = run.level() * 2 + usize::try_from(run.wave).unwrap_or(0);
    let number = if number < LAYOUTS { number } else { 4 + number % (LAYOUTS - 4) };
    let rows = (0..).zip(text(&format!("raid{number}")).split('/'));
    rows.flat_map(|(row, marks)| row_of(row, marks)).collect()
}

fn row_of(row: i32, marks: &'static str) -> impl Iterator<Item = Raider> {
    let held = (0..).zip(marks.bytes()).filter(|(_, mark)| *mark != b'.');
    held.map(move |(column, mark)| raider((column, row), rank_of(mark)))
}

impl Raid {
    pub(super) fn place(&mut self) {
        let origin = self.origin;
        for held in self.raiders.iter_mut().filter(|held| held.mood == Mood::Marching) {
            let (column, row) = held.home;
            held.at = (origin.0 + column * APART.0, origin.1 + row * APART.1);
        }
    }

    fn tempo(&self, grade: i32) -> u32 {
        let share = u32::try_from(self.raiders.len() * 100 / self.all.max(1)).unwrap_or(100);
        let base = 640 - 16 * u32::try_from(grade).unwrap_or(0);
        base * (25 + share * 3 / 4) / 100
    }

    pub(super) fn march(&mut self, ms: u32, run: &mut Run) -> Option<Cue> {
        let every = self.tempo(run.grade());
        if !self.due(Clock::March, (ms, every)) {
            return None;
        }
        self.steps += 1;
        self.advance();
        self.place();
        self.landed(run).or(Some(Cue::Step))
    }

    fn advance(&mut self) {
        let by = self.heading * STEP;
        let marching = self.raiders.iter().filter(|held| held.mood == Mood::Marching);
        if marching.map(|held| held.at.0 + by).any(|x| x < EDGES.0 || x > EDGES.1) {
            self.heading = -self.heading;
            self.origin.1 += DOWN;
        } else {
            self.origin.0 += by;
        }
    }

    fn landed(&mut self, run: &mut Run) -> Option<Cue> {
        let marching = self.raiders.iter().filter(|held| held.mood == Mood::Marching);
        let lowest = marching.map(|held| held.at.1).max().unwrap_or(0);
        if lowest < LINE {
            return None;
        }
        self.origin.1 -= (lowest - ORIGIN.1).min(5 * DOWN);
        self.place();
        Some(run.pain((self.hero, LINE)))
    }

    fn front(&self, at: usize) -> bool {
        let Some(held) = self.raiders.get(at) else { return false };
        let below = |other: &Raider| other.home.0 == held.home.0 && other.home.1 > held.home.1;
        !self.raiders.iter().any(below)
    }

    #[doc = "Lets the lowest raiders of some columns show their codes."]
    pub(super) fn wake(&mut self, run: &mut Run) {
        let most = usize::try_from(3 + run.grade() / 4).unwrap_or(3).min(6);
        let awake = self.raiders.iter().filter(|held| !held.code.is_empty()).count();
        for _ in awake..most {
            self.wake_one(run);
        }
    }

    fn wake_one(&mut self, run: &mut Run) {
        let ready = |at: &usize| self.may_wake(*at);
        let asleep: Vec<usize> = (0..self.raiders.len()).filter(ready).collect();
        if !asleep.is_empty() {
            let at = run.rng.pick(&asleep);
            self.name(at, run);
        }
    }

    fn may_wake(&self, at: usize) -> bool {
        let Some(held) = self.raiders.get(at) else { return false };
        held.code.is_empty()
            && if held.rank == Rank::Scale { self.loose(at) } else { self.front(at) }
    }

    #[doc = "The last two scales of the dragon can be shot, its head only once it is alone."]
    const fn loose(&self, at: usize) -> bool {
        let left = self.raiders.len();
        left == 1 || (at > 0 && at + 2 >= left)
    }

    pub(super) fn name(&mut self, at: usize, run: &mut Run) {
        let head = self.raiders.len() == 1 && run.boss();
        let length = if head { 5 } else { length_for(run) };
        let code = fresh(run, length, &self.codes());
        if let Some(held) = self.raiders.get_mut(at) {
            held.code = code;
        }
    }
}
