use super::{Clock, FEET, Flyer, LINE, Mood, Raid, Raider, Rank, SHELTERS};
use crate::Cue;
use crate::codes::{Coded, fresh, length_for};
use crate::run::Run;
use crate::spark::{Burst, Spot};

const ROOF: i32 = 128_000;
const COVER: i32 = 17_000;
const BODY: i32 = 13_000;
const LANTERN_SPEED: i32 = 34;
const LANTERN_TOP: i32 = 43_000;

fn moved(speed: i32, ms: u32) -> i32 {
    speed * i32::try_from(ms).unwrap_or(0)
}

impl Raid {
    pub(super) fn bombard(&mut self, ms: u32, run: &mut Run) -> Option<Cue> {
        let grade = run.grade();
        let every = u32::try_from(3_800 - 130 * grade).unwrap_or(2_000);
        let most = usize::try_from(1 + grade / 5).unwrap_or(1);
        if self.due(Clock::Bomb, (ms, every)) && self.bombs.len() < most {
            self.release(run);
        }
        self.sink(moved(13 + grade, ms));
        self.strike(run)
    }

    fn sink(&mut self, by: i32) {
        for bomb in &mut self.bombs {
            bomb.at.1 += by;
        }
    }

    fn release(&mut self, run: &mut Run) {
        let marching = self.raiders.iter().filter(|held| held.mood == Mood::Marching);
        let spots: Vec<_> = marching.map(|held| held.at).collect();
        let near = spots.iter().copied().min_by_key(|at| (at.0 - self.hero).abs());
        let any = run.rng.pick(&spots);
        let from = if run.rng.below(3) == 0 { Some(any) } else { near };
        let code = fresh(run, length_for(run), &self.codes());
        self.bombs.extend(from.map(|at| Flyer { at, code }));
    }

    fn strike(&mut self, run: &mut Run) -> Option<Cue> {
        let at = self.bombs.iter().position(|bomb| self.stopped(bomb.at))?;
        let spot = self.bombs.remove(at).at;
        let covered = self.shelter_over(spot.0).map(|hits| *hits -= 1).is_some();
        if !covered && (spot.0 - self.hero).abs() <= BODY {
            return Some(run.pain((self.hero, FEET - 10_000)));
        }
        run.spark(spot, (Burst::Hit, 0));
        covered.then_some(Cue::Break)
    }

    fn stopped(&self, at: (i32, i32)) -> bool {
        let covered = SHELTERS.iter().zip(self.shelters);
        let covered = covered.filter(|(_, hits)| *hits > 0);
        let covered = covered.map(|(x, _)| x).any(|x| (at.0 - x).abs() <= COVER);
        at.1 >= FEET - 6_000 || (covered && at.1 >= ROOF)
    }

    fn shelter_over(&mut self, x: i32) -> Option<&mut u32> {
        let mut held = SHELTERS.iter().zip(&mut self.shelters);
        held.find(|(middle, hits)| (x - **middle).abs() <= COVER && **hits > 0)
            .map(|(_, hits)| hits)
    }

    pub(super) fn swoop(&mut self, ms: u32, run: &mut Run) -> Option<Cue> {
        let every = u32::try_from(7_000 - 200 * run.grade()).unwrap_or(4_000);
        if self.due(Clock::Swoop, (ms, every)) {
            self.leave_ranks();
        }
        self.glide(ms, u32::try_from(6_500 - 160 * run.grade()).unwrap_or(4_000));
        self.landed_crow(run)
    }

    fn glide(&mut self, ms: u32, whole: u32) {
        for held in &mut self.raiders {
            glide(held, ms, (self.hero, whole));
        }
    }

    fn leave_ranks(&mut self) {
        let ready = |held: &&mut Raider| held.rank == Rank::Crow && !held.code.is_empty();
        let held = self.raiders.iter_mut().filter(|held| held.mood == Mood::Marching).find(ready);
        if let Some(held) = held {
            held.mood = Mood::Swooping(0, held.at);
        }
    }

    fn landed_crow(&mut self, run: &mut Run) -> Option<Cue> {
        let down = |held: &&mut Raider| held.mood != Mood::Marching && held.at.1 >= FEET - 12_000;
        self.raiders.iter_mut().find(down)?.mood = Mood::Marching;
        self.place();
        Some(run.pain((self.hero, FEET - 10_000)))
    }

    pub(super) fn float(&mut self, ms: u32, run: &mut Run) {
        if self.due(Clock::Lantern, (ms, 15_000)) && self.lantern.is_none() {
            let code = fresh(run, length_for(run) + 2, &self.codes());
            self.lantern = Some(Flyer { at: (0, LANTERN_TOP), code });
        }
        let by = moved(LANTERN_SPEED, ms);
        self.lantern.iter_mut().for_each(|lantern| lantern.at.0 += by);
        self.lantern.take_if(|lantern| lantern.at.0 > 320_000);
    }
}

fn glide(held: &mut Raider, ms: u32, (hero, whole): (i32, u32)) {
    let Mood::Swooping(age, from) = held.mood else { return };
    let age = (age + ms).min(whole);
    let part = i32::try_from(age * 1000 / whole.max(1)).unwrap_or(0);
    held.at = swing(from, hero, part);
    held.mood = Mood::Swooping(age, from);
}

#[doc = "Where a crow is after so many thousandths of its way to the hero, swinging from side to side."]
fn swing(from: Spot, hero: i32, part: i32) -> Spot {
    let swing = (part * 4 % 2000 - 1000).abs() - 500;
    let side = swing * 50 * (1000 - part) / 1000;
    let across = (hero - from.0) / 1000 * part;
    let down = (LINE + 16_000 - from.1) / 1000 * part;
    ((from.0 + across + side).clamp(8_000, 312_000), from.1 + down)
}
