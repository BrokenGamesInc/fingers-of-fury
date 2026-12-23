use super::Fight;
use crate::foe::{Foe, Kind, phrase, word_for};

const EMPTY_GAP_MS: u32 = 100;
const SPAWN_MS: u32 = 1600;
const SHORTEST_MS: u32 = 1300;
const BOSS_KEYS: u32 = 12;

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

    fn pack(&self) -> usize {
        usize::try_from(self.stage + 1).unwrap_or(3).min(3)
    }

    fn crowd(&self) -> usize {
        let more = u32::midpoint(self.stage * 2, self.wave);
        usize::try_from(2 + more).unwrap_or(5).min(5)
    }

    const fn quicken(&self, ms: u32) -> u32 {
        ms * 100 / (100 + 25 * self.stage)
    }

    fn spawn(&mut self) {
        let Some(kind) = self.field.queue.pop() else { return };
        let word = self.word(kind);
        let travel = self.quicken(base_travel(kind)).max(SHORTEST_MS);
        let number = self.field.number;
        self.foes.push(Foe { kind, word, done: 0, age: 0, travel, number });
        self.field.number += 1;
        self.field.wait = self.quicken(SPAWN_MS);
    }

    fn word(&mut self, kind: Kind) -> Vec<u8> {
        let keys = self.keys();
        if kind != Kind::Boss {
            return word_for(kind, &keys, &mut self.field.rng);
        }
        let length = usize::try_from(BOSS_KEYS + 4 * self.stage).unwrap_or(12);
        phrase(&keys, length, &mut self.field.rng)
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
