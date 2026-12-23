use super::{Fight, Mode, SPAR_FOES};
use crate::data::keys_of;
use crate::foe::{Foe, Order, side_for, word_for};

const GAP_MS: u32 = 200;

impl Fight {
    pub(super) fn march(&mut self, ms: u32) {
        for foe in &mut self.foes {
            foe.age += ms;
        }
        self.hurry();
        self.field.wait = self.field.wait.saturating_sub(ms);
        if self.field.wait == 0 && self.room() {
            self.spawn();
        }
    }

    fn hurry(&mut self) {
        if self.foes.len() < self.field.pace.least() {
            self.field.wait = self.field.wait.min(GAP_MS);
        }
    }

    fn room(&self) -> bool {
        let more = self.mode == Mode::Real || self.field.spawned < SPAR_FOES;
        more && self.foes.len() < self.field.pace.crowd()
    }

    fn spawn(&mut self) {
        let keys = keys_of(self.lesson);
        let length = 1 + self.field.rng.below(self.field.pace.longest());
        let word = word_for(Order { keys: &keys, length }, &mut self.field.rng);
        let slower = u32::try_from(word.len()).unwrap_or(1) * 500;
        let travel = self.field.pace.travel_ms(self.record.knockouts) + slower;
        self.enter(word, travel);
    }

    fn enter(&mut self, word: Vec<u8>, travel: u32) {
        let side = side_for(&word);
        self.foes.push(Foe { side, word, done: 0, age: 0, travel, number: self.field.spawned });
        self.field.spawned += 1;
        self.field.wait = self.field.pace.spawn_ms();
    }
}
