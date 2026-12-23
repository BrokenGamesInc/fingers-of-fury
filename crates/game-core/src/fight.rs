mod spawn;
mod strike;

use crate::foe::Foe;
use crate::pace::Pace;
use crate::rng::Rng;
use crate::{Cue, Side, Tally};

#[doc = "The focus a fighter starts with; wrong keys drain it."]
pub const FOCUS: u32 = 100;

const SPAR_FOES: u32 = 20;
const LIVES: u32 = 3;

#[doc = "Whether the fight is for practice or for real."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    #[doc = "A set number of foes, with hints and no way to lose."]
    Spar,
    #[doc = "Foes until three lives are lost."]
    Real,
}

#[doc = "The last knockout blow, for the front end to animate."]
#[derive(Debug, Clone, Copy)]
pub struct Strike {
    #[doc = "The side struck."]
    pub side: Side,
    #[doc = "How close the foe had come, in thousandths."]
    pub closeness: u32,
    #[doc = "Milliseconds since the blow."]
    pub age: u32,
}

#[doc = "A fight in progress."]
#[derive(Debug, Clone)]
pub struct Fight {
    #[doc = "The lesson whose keys are fought with."]
    pub lesson: usize,
    #[doc = "Practice or real."]
    pub mode: Mode,
    #[doc = "The attackers on the field."]
    pub foes: Vec<Foe>,
    #[doc = "Score, presses, lives and focus."]
    pub record: Record,
    #[doc = "The last knockout."]
    pub strike: Option<Strike>,
    field: Field,
}

#[derive(Debug, Clone)]
struct Field {
    pace: Pace,
    rng: Rng,
    spawned: u32,
    wait: u32,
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
    #[doc = "Milliseconds since the last mistake."]
    pub since_mistake: u32,
}

impl Default for Record {
    fn default() -> Self {
        let tally = Tally::default();
        Self { tally, score: 0, knockouts: 0, lives: LIVES, focus: FOCUS, since_mistake: u32::MAX }
    }
}

impl Fight {
    pub(crate) fn new(lesson: usize, mode: Mode, seed: u64) -> Self {
        let pace = match mode {
            Mode::Spar => Pace::new(0, 45),
            Mode::Real => Pace::new(15, 100),
        };
        Self::fresh(lesson, mode, (pace, Rng::new(seed)))
    }

    fn fresh(lesson: usize, mode: Mode, parts: (Pace, Rng)) -> Self {
        let (pace, rng) = parts;
        let field = Field { pace, rng, spawned: 0, wait: 1200 };
        let record = Record::default();
        Self { lesson, mode, foes: Vec::new(), record, field, strike: None }
    }

    #[doc = "How hard the fight is now, from 0 to 100."]
    #[must_use]
    pub const fn heat(&self) -> u32 {
        self.field.pace.heat()
    }

    #[doc = "True while the finger to use should be shown."]
    #[must_use]
    pub fn hinted(&self) -> bool {
        self.mode == Mode::Spar && (self.record.knockouts < 6 || self.record.since_mistake < 2500)
    }

    #[doc = "The foe closest to the hero."]
    #[must_use]
    pub fn nearest(&self) -> Option<&Foe> {
        self.foes.iter().max_by_key(|foe| foe.closeness())
    }

    #[doc = "True once the fight is over."]
    #[must_use]
    pub const fn over(&self) -> bool {
        match self.mode {
            Mode::Spar => self.field.spawned >= SPAR_FOES && self.foes.is_empty(),
            Mode::Real => self.record.lives == 0,
        }
    }

    pub(crate) fn tick(&mut self, ms: u32) -> Option<Cue> {
        self.record.tally.ms += if self.foes.is_empty() { 0 } else { ms };
        self.record.since_mistake = self.record.since_mistake.saturating_add(ms);
        if let Some(strike) = &mut self.strike {
            strike.age = strike.age.saturating_add(ms);
        }
        self.march(ms);
        self.arrive()
    }

    fn arrive(&mut self) -> Option<Cue> {
        let before = self.foes.len();
        self.foes.retain(|foe| foe.age < foe.travel);
        if self.foes.len() == before {
            return None;
        }
        self.hurt();
        Some(Cue::Hurt)
    }

    fn hurt(&mut self) {
        self.record.tally.combo = 0;
        self.record.since_mistake = 0;
        self.field.pace.cooler(12);
        self.foes.iter_mut().for_each(|foe| foe.age /= 2);
        if self.mode == Mode::Real {
            self.record.lives = self.record.lives.saturating_sub(1);
        }
    }
}
