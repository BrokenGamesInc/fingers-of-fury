mod fury;
mod record;
mod spawn;
mod strike;
mod tick;
mod wave;

use crate::data::{keys_of, lesson_count};
use crate::foe::{Foe, Kind};
use crate::rng::Rng;

pub use record::{Blow, Record};

#[doc = "The focus a fighter starts with; wrong keys drain it."]
pub const FOCUS: u32 = 100;
#[doc = "The fury that fills the special move."]
pub const FURY: u32 = 20;

#[doc = "Whether the fight is for practice or for real."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    #[doc = "One wave, with hints and no way to lose."]
    Spar,
    #[doc = "The arcade run: waves and bosses until the lives are gone."]
    Real,
}

#[doc = "A title shown between the waves."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    #[doc = "A new stage begins."]
    Stage,
    #[doc = "The next wave begins."]
    Wave,
    #[doc = "The boss arrives."]
    Boss,
}

#[doc = "A fight in progress."]
#[derive(Debug, Clone)]
pub struct Fight {
    #[doc = "The lesson the run started from."]
    pub lesson: usize,
    #[doc = "Practice or real."]
    pub mode: Mode,
    #[doc = "The attackers on the field."]
    pub foes: Vec<Foe>,
    #[doc = "Score, presses, lives, focus and fury."]
    pub record: Record,
    #[doc = "The latest hits, for the front end to animate."]
    pub blows: Vec<Blow>,
    #[doc = "Levels beaten in this run."]
    pub stage: u32,
    #[doc = "The wave of this level, from 0; the fourth is the boss."]
    pub wave: u32,
    #[doc = "The title on screen and the milliseconds it has left."]
    pub card: Option<(Card, u32)>,
    #[doc = "The bonus the last wave earned for taking no damage."]
    pub bonus: u32,
    #[doc = "True once the last boss of the game has fallen."]
    pub champion: bool,
    field: Field,
}

#[derive(Debug, Clone)]
struct Field {
    rng: Rng,
    queue: Vec<Kind>,
    number: u32,
    wait: u32,
    freeze: u32,
    hurt: bool,
}

impl Fight {
    pub(crate) fn new(lesson: usize, mode: Mode, seed: u64) -> Self {
        let rng = Rng::new(seed);
        let field = Field { rng, queue: Vec::new(), number: 0, wait: 300, freeze: 0, hurt: false };
        let mut fight = Self::empty(lesson, mode, field);
        fight.open();
        fight
    }

    fn empty(lesson: usize, mode: Mode, field: Field) -> Self {
        let (foes, blows, record) = (Vec::new(), Vec::new(), Record::default());
        let (stage, wave, card, bonus, champion) = (0, 0, None, 0, false);
        Self { lesson, mode, foes, record, blows, stage, wave, card, bonus, champion, field }
    }

    #[doc = "The level being played, from 0: it sets the keys and the difficulty."]
    #[must_use]
    pub fn keys_lesson(&self) -> usize {
        let on = usize::try_from(self.stage).unwrap_or(0);
        (self.lesson + on).min(lesson_count() - 1)
    }

    fn keys(&self) -> Vec<u8> {
        keys_of(self.keys_lesson())
    }

    fn grade(&self) -> u32 {
        let level = u32::try_from(self.keys_lesson()).unwrap_or(0);
        if self.mode == Mode::Spar { 0 } else { level }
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
            Mode::Spar => self.field.queue.is_empty() && self.foes.is_empty(),
            Mode::Real => self.champion || self.record.lives == 0,
        }
    }
}
