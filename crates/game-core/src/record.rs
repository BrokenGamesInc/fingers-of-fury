use crate::Tally;

#[doc = "The focus a fighter starts with; wrong keys drain it."]
pub const FOCUS: u32 = 100;
#[doc = "The fury that fills the special move."]
pub const FURY: u32 = 20;

const LIVES: u32 = 3;
const MOST_LIVES: u32 = 5;
const EXTRA_LIFE: u32 = 25_000;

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
    pub(crate) const fn gain(&mut self, points: u32) {
        self.score += points;
        if self.score < self.extra {
            return;
        }
        self.extra *= 2;
        if self.lives < MOST_LIVES {
            self.lives += 1;
        }
    }

    #[doc = "The multiplier the running combo earns."]
    #[must_use]
    pub fn multiplier(&self) -> u32 {
        1 + (self.tally.combo / 10).min(4)
    }

    pub(crate) fn slip(&mut self, wanted: Option<u8>) {
        self.tally.miss(wanted);
        self.since_mistake = 0;
        self.score = self.score.saturating_sub(25);
        self.fury /= 2;
    }

    pub(crate) const fn drain(&mut self) -> bool {
        self.focus = self.focus.saturating_sub(20);
        if self.focus > 0 {
            return false;
        }
        self.focus = FOCUS;
        self.lives = self.lives.saturating_sub(1);
        true
    }

    pub(crate) fn rally(&mut self, focus: u32, fury: u32) {
        self.focus = (self.focus + focus).min(FOCUS);
        self.fury = (self.fury + fury).min(FURY);
    }
}
