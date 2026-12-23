use super::FOCUS;
use crate::foe::Kind;
use crate::{Side, Tally};

const LIVES: u32 = 3;
const MOST_LIVES: u32 = 5;
const EXTRA_LIFE: u32 = 25_000;

#[doc = "One hit, for the front end to animate."]
#[derive(Debug, Clone, Copy)]
pub struct Blow {
    #[doc = "The side struck."]
    pub side: Side,
    #[doc = "How close the foe had come, in thousandths."]
    pub closeness: u32,
    #[doc = "The sort of foe."]
    pub kind: Kind,
    #[doc = "Points the hit won."]
    pub points: u32,
    #[doc = "True when the foe fell."]
    pub down: bool,
    #[doc = "Milliseconds since the hit."]
    pub age: u32,
}

#[doc = "What a fight has earned and cost."]
#[derive(Debug, Clone)]
pub struct Record {
    #[doc = "Presses so far."]
    pub tally: Tally,
    #[doc = "Points so far."]
    pub score: u32,
    #[doc = "Foes knocked out."]
    pub knockouts: u32,
    #[doc = "Lives left."]
    pub lives: u32,
    #[doc = "Focus left."]
    pub focus: u32,
    #[doc = "Fury gathered for the special move."]
    pub fury: u32,
    #[doc = "Milliseconds since the last mistake."]
    pub since_mistake: u32,
    extra: u32,
}

impl Default for Record {
    fn default() -> Self {
        let (tally, extra, since_mistake) = (Tally::default(), EXTRA_LIFE, u32::MAX);
        let (score, knockouts, fury) = (0, 0, 0);
        Self { tally, score, knockouts, lives: LIVES, focus: FOCUS, fury, since_mistake, extra }
    }
}

impl Record {
    pub(super) const fn gain(&mut self, points: u32) {
        self.score += points;
        if self.score < self.extra {
            return;
        }
        self.extra *= 2;
        if self.lives < MOST_LIVES {
            self.lives += 1;
        }
    }
}
