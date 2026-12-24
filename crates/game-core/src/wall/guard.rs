use super::ball::Ball;
use super::{BOARD, Drop, Gift, Wall};
use crate::Cue;
use crate::run::Run;
use crate::spark::{Burst, Spot};

const HALF: (i32, i32) = (24_000, 16_000);
const TOP: i32 = 62_000;
const MEND_MS: u32 = 2_600;

#[doc = "The boss: a stone guardian that slides over the wall and mends it."]
#[derive(Debug, Clone)]
pub struct Guard {
    #[doc = "The middle of it."]
    pub at: Spot,
    #[doc = "Hits it still takes."]
    pub hits: u32,
    #[doc = "Hits it took at the start."]
    pub most: u32,
    #[doc = "Milliseconds since it was last hit."]
    pub since: u32,
    speed: i32,
    mend: u32,
    throw: u32,
}

impl Guard {
    pub(super) fn new(grade: i32) -> Self {
        let hits = 7 + u32::try_from(grade / 2).unwrap_or(0);
        let (at, speed) = ((BOARD / 2, TOP), 22 + 2 * grade);
        Self { at, hits, most: hits, since: 9_999, speed, mend: MEND_MS, throw: 5_000 }
    }

    pub(super) const fn covers(&self, spot: Spot) -> bool {
        (spot.0 - self.at.0).abs() < HALF.0 && (spot.1 - self.at.1).abs() < HALF.1
    }

    pub(super) const fn repel(&self, ball: &mut Ball) {
        let away = if ball.at.1 < self.at.1 { -1 } else { 1 };
        ball.at.1 = self.at.1 + away * (HALF.1 + 3_000);
        ball.speed.1 = ball.speed.1.abs() * away;
    }

    fn slide(&mut self, ms: u32) {
        self.since = self.since.saturating_add(ms);
        self.at.0 += self.speed * i32::try_from(ms).unwrap_or(0);
        let held = self.at.0.clamp(HALF.0, BOARD - HALF.0);
        if held != self.at.0 {
            self.speed = -self.speed;
            self.at.0 = held;
        }
    }
}

const fn due(left: &mut u32, ms: u32, every: u32) -> bool {
    *left = left.saturating_sub(ms);
    if *left > 0 {
        return false;
    }
    *left = every;
    true
}

impl Wall {
    pub(super) fn menace(&mut self, ms: u32, run: &mut Run) {
        let Some(guard) = &mut self.guard else { return };
        guard.slide(ms);
        if due(&mut guard.throw, ms, 6_000) {
            self.drops.push(Drop { at: guard.at, gift: Gift::Fang });
        }
        if due(&mut guard.mend, ms, MEND_MS) {
            self.mend(run);
        }
    }

    fn mend(&mut self, run: &mut Run) {
        let mut gaps = self.bricks.gaps();
        gaps.retain(|place| self.clear_of_balls(*place));
        let place = run.rng.pick(&gaps);
        if gaps.contains(&place) && place >= 4 * super::COLUMNS {
            self.bricks.mend(place);
        }
    }

    fn clear_of_balls(&self, place: usize) -> bool {
        let (x, y) = super::Bricks::middle(place);
        self.balls.iter().all(|ball| (ball.at.0 - x).abs() + (ball.at.1 - y).abs() > 24_000)
    }

    pub(super) fn wound(&mut self, (at, force): (Spot, u32), run: &mut Run) -> Cue {
        let Some(guard) = &mut self.guard else { return Cue::Bounce };
        guard.hits = guard.hits.saturating_sub(force);
        guard.since = 0;
        let fell = guard.hits == 0;
        run.win(at, if fell { (Burst::Down, 5000) } else { (Burst::Hit, 300) });
        if fell { Cue::Knockout } else { Cue::Good }
    }
}
