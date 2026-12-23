use super::{Blow, FURY, Fight};
use crate::Cue;
use crate::foe::Kind;

const BOSS_DAMAGE: usize = 6;

impl Fight {
    pub(crate) fn unleash(&mut self) -> Option<Cue> {
        if self.record.fury < FURY || self.foes.is_empty() {
            return None;
        }
        for at in (0..self.foes.len()).rev() {
            self.blast(at);
        }
        self.record.fury = 0;
        Some(Cue::Fury)
    }

    fn blast(&mut self, at: usize) {
        let Some(foe) = self.foes.get_mut(at) else { return };
        let (side, closeness, kind) = (foe.side(), foe.closeness(), foe.kind);
        let reach = if kind == Kind::Boss { BOSS_DAMAGE } else { foe.word.len() };
        foe.done = (foe.done + reach).min(foe.word.len());
        let down = foe.wants().is_none();
        let points = if down { self.fell(at, 0) * self.multiplier() } else { 0 };
        self.record.gain(points);
        self.blows.push(Blow { side, closeness, kind, points, down, age: 0 });
    }
}
