use super::{Fight, Mode};
use crate::data::WORLD;
use crate::foe::{Foe, Kind, phrase, word_for};

const EMPTY_GAP_MS: u32 = 100;
const SPAWN_MS: u32 = 1600;
const SHORTEST_MS: u32 = 1000;
const BOSS_KEYS: u32 = 12;
const MOST_BOSS_KEYS: u32 = 30;
const BOSS_MORE_MS: u32 = 800;
const SLOPE: u32 = 3;
const EARLY: u32 = 600;
const HOT: u32 = 40;
const MOST_HEAT: u32 = 8;
const HEAT_SPEED: u32 = 30;

impl Fight {
    pub(super) fn arrivals(&mut self, ms: u32) {
        if self.foes.len() < self.pack() {
            self.field.wait = self.field.wait.min(EMPTY_GAP_MS);
        }
        self.field.wait = self.field.wait.saturating_sub(ms);
        if self.field.wait == 0 && self.foes.len() < self.crowd() {
            self.spawn();
        }
    }

    fn heat(&self) -> u32 {
        if self.mode == Mode::Spar { 0 } else { self.field.warmth / HOT }
    }

    #[doc = "Early hits in a row make the fight hotter. A slip never cools it, or slipping would win a rest."]
    pub(super) fn warm(&mut self, closeness: u32) {
        let early = closeness < EARLY && self.record.tally.combo > 1;
        self.field.warmth = (self.field.warmth + u32::from(early)).min(HOT * MOST_HEAT);
    }

    fn pack(&self) -> usize {
        usize::try_from(1 + self.grade() / 8 + self.heat()).unwrap_or(3).min(3)
    }

    fn crowd(&self) -> usize {
        let more = u32::midpoint(self.grade() / 4, self.wave) + self.heat();
        usize::try_from(2 + more).unwrap_or(6).min(6)
    }

    fn quicken(&self, ms: u32) -> u32 {
        ms * 100 / (100 + SLOPE * self.grade() + HEAT_SPEED * self.heat())
    }

    fn spawn(&mut self) {
        let Some(kind) = self.field.queue.pop() else { return };
        let keys = self.word(kind);
        let travel = self.travel(kind);
        let (number, world) = (self.field.number, self.keys_lesson() / WORLD);
        let (done, slipped, age) = (0, false, 0);
        self.foes.push(Foe { kind, word: keys, done, slipped, age, travel, number, world });
        self.field.number += 1;
        self.field.wait = self.quicken(SPAWN_MS);
    }

    fn travel(&self, kind: Kind) -> u32 {
        let longer = if kind == Kind::Boss { BOSS_MORE_MS * self.grade() } else { 0 };
        self.quicken(base_travel(kind) + longer).max(SHORTEST_MS)
    }

    fn word(&mut self, kind: Kind) -> Vec<u8> {
        let pool = self.pool();
        if kind != Kind::Boss {
            return word_for(kind, &pool, &mut self.field.rng);
        }
        let length = (BOSS_KEYS + 2 * self.grade()).min(MOST_BOSS_KEYS);
        let length = usize::try_from(length).unwrap_or(12);
        phrase(&pool, length, &mut self.field.rng)
    }
}

const fn base_travel(kind: Kind) -> u32 {
    match kind {
        Kind::Grunt => 5000,
        Kind::Runner => 3200,
        Kind::Guard => 6500,
        Kind::Dodger => 5500,
        Kind::Boss => 14_000,
    }
}
