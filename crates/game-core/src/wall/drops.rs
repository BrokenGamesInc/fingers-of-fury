use super::ball::Ball;
use super::{Bricks, GROUND, STAFF, Wall};
use crate::Cue;
use crate::run::Run;
use crate::spark::{Burst, Spot};

const FALL: i32 = 46;
const LONG_MS: u32 = 12_000;
const SLOW_MS: u32 = 9_000;
const RARITY: usize = 5;
const MOST_LIVES: u32 = 5;

#[doc = "What a falling thing does when it is caught."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gift {
    #[doc = "A longer staff."]
    Long,
    #[doc = "Two more balls."]
    Split,
    #[doc = "Slower balls."]
    Slow,
    #[doc = "Balls that burn through bricks."]
    Burn,
    #[doc = "One more life."]
    Life,
    #[doc = "Thrown by the boss: it drains focus."]
    Fang,
}

#[doc = "Something falling to the ground."]
#[derive(Debug, Clone, Copy)]
pub struct Drop {
    #[doc = "Where it is."]
    pub at: Spot,
    #[doc = "What it does."]
    pub gift: Gift,
}

const fn gift_of(roll: usize) -> Gift {
    match roll {
        0..=2 => Gift::Long,
        3..=5 => Gift::Split,
        6..=7 => Gift::Slow,
        8..=9 => Gift::Burn,
        _ => Gift::Life,
    }
}

impl Wall {
    pub(super) fn drop_from(&mut self, place: usize, run: &mut Run) {
        if self.drops.len() < 2 && run.rng.below(RARITY) == 0 {
            let gift = gift_of(run.rng.below(11));
            self.drops.push(Drop { at: Bricks::middle(place), gift });
        }
    }

    pub(super) fn fall(&mut self, ms: u32, run: &mut Run) -> Option<Cue> {
        self.sink(FALL * i32::try_from(ms).unwrap_or(0));
        let (near, half) = (self.hero, self.half() + 5_000);
        let caught = |drop: &Drop| drop.at.1 >= STAFF && (drop.at.0 - near).abs() <= half;
        let taken = self.drops.iter().copied().find(caught);
        self.drops.retain(|drop| drop.at.1 < GROUND && !caught(drop));
        taken.map(|drop| self.take(drop, run))
    }

    fn sink(&mut self, by: i32) {
        for drop in &mut self.drops {
            drop.at.1 += by;
        }
    }

    fn take(&mut self, drop: Drop, run: &mut Run) -> Cue {
        if drop.gift == Gift::Fang {
            run.spark(drop.at, (Burst::Hurt, 0));
            return run.worn();
        }
        run.win(drop.at, (Burst::Gift, 200));
        self.give(drop.gift, run);
        Cue::Gift
    }

    fn give(&mut self, gift: Gift, run: &mut Run) {
        match gift {
            Gift::Long => self.long = LONG_MS,
            Gift::Slow => self.slow = SLOW_MS,
            Gift::Split => self.split(),
            Gift::Burn => self.burn(10),
            Gift::Life => run.record.lives = (run.record.lives + 1).min(MOST_LIVES),
            Gift::Fang => {}
        }
    }

    pub(super) fn burn(&mut self, bricks: u32) {
        for ball in &mut self.balls {
            ball.burning = ball.burning.max(bricks);
        }
    }

    fn split(&mut self) {
        let Some(first) = self.balls.first() else { return };
        let (at, (x, y)) = (first.at, first.speed);
        let up = -y.abs();
        self.balls.push(Ball::served(at, (-x, up)));
        self.balls.push(Ball::served(at, (x / 2 + 20, up)));
        self.balls.truncate(3);
    }
}
