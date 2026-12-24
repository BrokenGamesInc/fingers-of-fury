use crate::data::{keys_of, lesson_count};
use crate::fight::Card;
use crate::pool::{Lean, Plan, Pool};
use crate::record::Record;
use crate::rng::Rng;
use crate::spark::{Burst, Spark, Spot};
use crate::{Cue, Key, Mode};

const HINTS: u32 = 20;
const LAST_WAVE: u32 = 2;
const LIFE_BONUS: u32 = 10_000;
const CARD_MS: u32 = 1400;
const STAGE_CARD_MS: u32 = 3200;
const SPARK_MS: u32 = 600;

#[doc = "One run through the levels of a mini game: two waves and a boss each."]
#[derive(Debug, Clone, Default)]
pub struct Run {
    #[doc = "The lesson the run started from."]
    pub lesson: usize,
    #[doc = "Practice with no lives to lose, or for real."]
    pub mode: Mode,
    #[doc = "Levels beaten in this run."]
    pub stage: u32,
    #[doc = "The wave of this level, from 0; the last is the boss."]
    pub wave: u32,
    #[doc = "The title on screen and the milliseconds it has left."]
    pub card: Option<(Card, u32)>,
    #[doc = "The bonus the last wave earned for taking no damage."]
    pub bonus: u32,
    #[doc = "True once the last boss of the game has fallen."]
    pub champion: bool,
    #[doc = "Score, presses, lives, focus and fury."]
    pub record: Record,
    #[doc = "The latest flashes."]
    pub sparks: Vec<Spark>,
    pub(crate) rng: Rng,
    pub(crate) lean: Lean,
    done: bool,
    hurt: bool,
}

impl Run {
    pub(crate) fn new(plan: Plan, seed: u64) -> Self {
        let Plan { lesson, lean, mode } = plan;
        let (card, rng) = (Some((Card::Stage, STAGE_CARD_MS)), Rng::new(seed));
        Self { lesson, mode, card, rng, lean, ..Self::default() }
    }

    #[doc = "The level being played, from 0: it sets the keys and the difficulty."]
    #[must_use]
    pub fn level(&self) -> usize {
        let on = usize::try_from(self.stage).unwrap_or(0);
        (self.lesson + on).min(lesson_count() - 1)
    }

    #[doc = "True on the wave of the boss."]
    #[must_use]
    pub const fn boss(&self) -> bool {
        self.wave == LAST_WAVE
    }

    pub(crate) fn keys(&self) -> Vec<u8> {
        keys_of(self.level())
    }

    #[doc = "The keys a run made to measure is about, or none in an ordinary one."]
    #[must_use]
    pub fn about(&self) -> Option<Vec<u8>> {
        self.lean.about()
    }

    pub(crate) fn pool(&self) -> Pool {
        self.lean.pool(self.level())
    }

    pub(crate) fn grade(&self) -> i32 {
        let level = i32::try_from(self.lean.grade_at(self.level())).unwrap_or(0);
        if self.mode == Mode::Spar { 0 } else { level }
    }

    #[doc = "True while the finger to use should be shown."]
    #[must_use]
    pub fn hinted(&self) -> bool {
        let record = &self.record;
        self.mode == Mode::Spar && (record.tally.right < HINTS || record.since_mistake < 2500)
    }

    pub(crate) const fn over(&self) -> bool {
        self.champion || self.done || self.record.lives == 0
    }

    pub(crate) fn right(&mut self) -> Cue {
        self.record.tally.hit();
        self.record.rally(1, 0);
        Cue::Good
    }

    pub(crate) fn wrong(&mut self, wanted: Option<u8>) -> Cue {
        self.record.slip(wanted);
        self.worn()
    }

    #[doc = "Drains focus, and a life once it is gone."]
    pub(crate) const fn worn(&mut self) -> Cue {
        if self.strain() { Cue::Hurt } else { Cue::Wrong }
    }

    const fn strain(&mut self) -> bool {
        let worn = matches!(self.mode, Mode::Real) && self.record.drain();
        self.hurt |= worn;
        worn
    }

    pub(crate) fn pain(&mut self, at: Spot) -> Cue {
        self.record.tally.combo = 0;
        self.record.since_mistake = 0;
        self.record.lives -= u32::from(self.mode == Mode::Real).min(self.record.lives);
        self.hurt = true;
        self.spark(at, (Burst::Hurt, 0));
        Cue::Hurt
    }

    pub(crate) fn win(&mut self, at: Spot, (burst, points): (Burst, u32)) {
        let points = points * self.record.multiplier();
        self.record.gain(points);
        self.record.knockouts += u32::from(burst == Burst::Down);
        self.spark(at, (burst, points));
    }

    pub(crate) fn spark(&mut self, at: Spot, (burst, points): (Burst, u32)) {
        self.sparks.push(Spark { at, burst, points, age: 0 });
    }

    pub(crate) fn fade(&mut self, ms: u32, asked: bool) {
        self.record.since_mistake = self.record.since_mistake.saturating_add(ms);
        self.record.tally.ms += if asked && self.card.is_none() { ms } else { 0 };
        for spark in &mut self.sparks {
            spark.age += ms;
        }
        self.sparks.retain(|spark| spark.age < SPARK_MS);
    }

    pub(crate) fn titled(&mut self, ms: u32) -> bool {
        let Some((card, left)) = self.card else { return false };
        self.card = (left > ms).then_some((card, left.saturating_sub(ms)));
        true
    }

    pub(crate) fn next_wave(&mut self) {
        self.reward();
        self.done = self.ends();
        if self.last_boss() && !self.lean.practice() {
            return self.crown();
        }
        self.stage += u32::from(self.boss());
        self.wave = if self.boss() { 0 } else { self.wave + 1 };
        self.card = Some(self.title());
    }

    #[doc = "True when nothing follows the wave being closed."]
    fn ends(&self) -> bool {
        self.mode == Mode::Spar || (self.boss() && self.lean.last == Some(self.level()))
    }

    fn last_boss(&self) -> bool {
        self.boss() && self.level() + 1 == lesson_count()
    }

    const fn crown(&mut self) {
        self.champion = true;
        self.record.gain(LIFE_BONUS * self.record.lives);
    }

    const fn reward(&mut self) {
        self.bonus = if self.hurt { 0 } else { 1000 * (self.stage + 1) };
        self.record.gain(self.bonus);
        self.hurt = false;
    }

    const fn title(&self) -> (Card, u32) {
        match self.wave {
            0 => (Card::Stage, STAGE_CARD_MS),
            LAST_WAVE => (Card::Boss, CARD_MS),
            _ => (Card::Wave, CARD_MS),
        }
    }

    pub(crate) fn skip_title(&mut self, key: Key) {
        if key == Key::Space && self.card.is_some_and(|(_, left)| left + 600 < STAGE_CARD_MS) {
            self.card = None;
        }
    }
}
