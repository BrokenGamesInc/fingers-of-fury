mod blow;
mod fury;
mod spawn;
mod strike;
mod tick;
mod wave;

use crate::data::lesson_count;
use crate::foe::{Foe, Kind};
use crate::pool::{Lean, Plan, Pool};
use crate::record::Record;
use crate::rng::Rng;
use crate::{Cabinet, Tally};

pub use blow::{Blow, Technique};

const FIRST_WAIT_MS: u32 = 300;

#[doc = "Whether the fight is for practice or for real."]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    #[doc = "One wave, with hints and no way to lose."]
    #[default]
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
#[derive(Debug, Clone, Default)]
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
    pub(crate) lean: Lean,
    done: bool,
    field: Field,
}

#[derive(Debug, Clone, Default)]
struct Field {
    rng: Rng,
    queue: Vec<Kind>,
    number: u32,
    wait: u32,
    freeze: u32,
    hurt: bool,
    warmth: u32,
}

impl Fight {
    pub(crate) fn new(plan: Plan, seed: u64) -> Self {
        let Plan { lesson, lean, mode } = plan;
        let field = Field { rng: Rng::new(seed), wait: FIRST_WAIT_MS, ..Field::default() };
        let mut fight = Self { lesson, mode, lean, field, ..Self::default() };
        fight.open();
        fight
    }

    #[doc = "The level being played, from 0: it sets the keys and the difficulty."]
    #[must_use]
    pub fn keys_lesson(&self) -> usize {
        let on = usize::try_from(self.stage).unwrap_or(0);
        (self.lesson + on).min(lesson_count() - 1)
    }

    #[doc = "The keys a run made to measure is about, or none in an ordinary one."]
    #[must_use]
    pub fn about(&self) -> Option<Vec<u8>> {
        self.lean.about()
    }

    fn pool(&self) -> Pool {
        self.lean.pool(self.keys_lesson())
    }

    fn grade(&self) -> u32 {
        let level = u32::try_from(self.lean.grade_at(self.keys_lesson())).unwrap_or(0);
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

    #[doc = "The last key struck of the nearest foe's run of keys, when nothing pays for waiting with the next one."]
    pub(crate) fn midway(&self) -> Option<u8> {
        let paused = |foe: &&Foe| match foe.kind {
            Kind::Boss => foe.done.is_multiple_of(4),
            kind => kind == Kind::Dodger,
        };
        let foe = self.nearest().filter(|foe| !paused(foe))?;
        foe.word.get(foe.done.checked_sub(1)?).copied()
    }

    #[doc = "The save slot of its first level, the levels beaten and the presses made."]
    pub(crate) fn standing(&self) -> (usize, u32, &Tally) {
        let beaten = self.stage + u32::from(self.champion);
        (Cabinet::Fight.slot(self.lesson), beaten, &self.record.tally)
    }

    #[doc = "True once the fight is over."]
    #[must_use]
    pub const fn over(&self) -> bool {
        match self.mode {
            Mode::Spar => self.field.queue.is_empty() && self.foes.is_empty(),
            Mode::Real => self.champion || self.done || self.record.lives == 0,
        }
    }
}
