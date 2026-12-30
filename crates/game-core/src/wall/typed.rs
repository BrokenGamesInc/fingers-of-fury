use super::{BOARD, Gift, HALF, STAFF, Wall};
use crate::Cue;
use crate::run::Run;
use crate::spark::{Burst, Spot};

#[doc = "A ball met with less time than this left burns through bricks."]
pub const CLOSE_MS: u32 = 380;

#[derive(Debug, Clone, Copy)]
enum Prize {
    Ball(usize, i32, u32),
    Gift(i32),
}

#[doc = "What meeting a ball earns."]
struct Meeting {
    burning: u32,
    focus: u32,
    fury: u32,
    points: u32,
    burst: Burst,
}

const EARLY: Meeting = Meeting { burning: 0, focus: 1, fury: 1, points: 25, burst: Burst::Hit };
const LATE: Meeting = Meeting { burning: 3, focus: 4, fury: 2, points: 150, burst: Burst::Close };

impl Wall {
    pub(super) fn type_key(&mut self, key: u8, run: &mut Run) -> Option<Cue> {
        if let Some((lane, prize)) = self.aimed(key) {
            return Some(self.type_lane((lane, prize), run));
        }
        let wrong = self.falling(None).is_some() && !self.just_missed(key);
        wrong.then(|| run.wrong(self.next_key()))
    }

    #[doc = "True for the key of a ball that has only now fallen past the staff: too late, but no slip."]
    fn just_missed(&self, key: u8) -> bool {
        let mut gone = self.balls.iter().filter(|ball| ball.gone() && !ball.claimed);
        gone.any(|ball| self.lanes.next_of(self.lane_at(ball.at.0)) == Some(key))
    }

    fn aimed(&self, key: u8) -> Option<(usize, Prize)> {
        let going = self.lanes.typing.map(|(lane, _)| lane);
        let going = going.filter(|lane| self.lanes.next_of(*lane) == Some(key));
        let lane = going.or_else(|| self.fresh_lane(key))?;
        self.prize(lane).map(|prize| (lane, prize))
    }

    #[doc = "The lane a key starts. A lane half typed cannot be started again by its first key."]
    fn fresh_lane(&self, key: u8) -> Option<usize> {
        let begun = |lane: &usize| self.lanes.typing.is_some_and(|(held, _)| held == *lane);
        self.lanes.started_by(key).filter(|lane| !begun(lane))
    }

    fn prize(&self, lane: usize) -> Option<Prize> {
        let ball = self.falling(Some(lane)).map(|(ball, x, ms)| Prize::Ball(ball, x, ms));
        ball.or_else(|| self.gift_in(lane).map(Prize::Gift))
    }

    fn type_lane(&mut self, (lane, prize): (usize, Prize), run: &mut Run) -> Cue {
        run.record.tally.hit();
        self.lanes.typing.take_if(|(held, _)| *held != lane);
        if self.lanes.advance(lane) {
            self.go(prize, run);
            self.lanes.redeal(lane, run);
        }
        Cue::Good
    }

    fn go(&mut self, prize: Prize, run: &mut Run) {
        match prize {
            Prize::Ball(ball, landing, ms) => self.meet((ball, landing, ms), run),
            Prize::Gift(x) => self.goal = x.clamp(HALF, BOARD - HALF),
        }
    }

    fn meet(&mut self, (ball, landing, ms): (usize, i32, u32), run: &mut Run) {
        let prize = if ms <= CLOSE_MS { LATE } else { EARLY };
        if let Some(ball) = self.balls.get_mut(ball) {
            ball.claimed = true;
            ball.burning = ball.burning.max(prize.burning);
        }
        run.record.rally(prize.focus, prize.fury);
        run.win((landing, STAFF), (prize.burst, prize.points));
    }

    #[doc = "Where to stand for the soonest ball already typed for."]
    pub(super) fn next_catch(&self) -> Option<i32> {
        let solid = |at: Spot| self.solid(at);
        let claimed = self.balls.iter().filter(|ball| ball.claimed);
        let landings = claimed.filter_map(|ball| ball.landing(&solid, self.sight));
        landings.min_by_key(|(_, ms)| *ms).map(|(x, _)| self.stand(x))
    }

    fn landings(&self) -> impl Iterator<Item = (usize, i32, u32)> {
        let solid = |at: Spot| self.solid(at);
        let falling = self.balls.iter().enumerate().filter(|(_, ball)| !ball.claimed);
        falling.filter_map(move |(at, ball)| {
            ball.landing(&solid, self.sight).map(|(x, ms)| (at, x, ms))
        })
    }

    #[doc = "The next ball to come down, in one lane or in any."]
    fn falling(&self, lane: Option<usize>) -> Option<(usize, i32, u32)> {
        let here = |x: i32| lane.is_none_or(|lane| self.lane_at(x) == lane);
        self.landings().filter(|(_, x, _)| here(*x)).min_by_key(|(_, _, ms)| *ms)
    }

    #[doc = "The lanes a ball is about to land in, soonest first: the lane, the place and the milliseconds left."]
    #[must_use]
    pub fn threats(&self) -> Vec<(usize, i32, u32)> {
        let mut held: Vec<_> = self.landings().map(|(_, x, ms)| (self.lane_at(x), x, ms)).collect();
        held.sort_by_key(|(_, _, ms)| *ms);
        held
    }

    fn gift_in(&self, lane: usize) -> Option<i32> {
        let good = self.drops.iter().filter(|drop| drop.gift != Gift::Fang);
        good.map(|drop| drop.at.0).find(|x| self.lane_at(*x) == lane)
    }

    pub(super) fn next_key(&self) -> Option<u8> {
        let threats = self.threats();
        let going = self.lanes.typing.map(|(lane, _)| lane);
        let going = going.filter(|lane| threats.iter().any(|(held, ..)| held == lane));
        let lane = going.or_else(|| threats.first().map(|(lane, ..)| *lane))?;
        self.lanes.next_of(lane)
    }
}
