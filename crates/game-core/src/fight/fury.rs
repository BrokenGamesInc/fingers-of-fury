use super::{Blow, Fight};
use crate::foe::Kind;
use crate::{Cue, FURY};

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
        let blow = Blow::on(foe);
        let reach = if foe.kind == Kind::Boss { BOSS_DAMAGE } else { foe.word.len() };
        foe.done = (foe.done + reach).min(foe.word.len());
        let down = foe.wants().is_none();
        let points = if down { self.fell(at, 0) * self.multiplier() } else { 0 };
        self.record.gain(points);
        self.blows.push(Blow { points, down, ..blow });
    }
}
