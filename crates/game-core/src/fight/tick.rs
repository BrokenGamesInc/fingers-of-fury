use super::{Fight, Mode};
use crate::Cue;
use crate::foe::{Foe, Kind};

const BLOW_MS: u32 = 600;

impl Fight {
    pub(crate) fn tick(&mut self, ms: u32) -> Option<Cue> {
        self.fade(ms);
        if self.waiting(ms) {
            return None;
        }
        self.march(ms);
        self.arrive().or_else(|| self.close_wave())
    }

    fn fade(&mut self, ms: u32) {
        self.record.since_mistake = self.record.since_mistake.saturating_add(ms);
        self.record.tally.ms += if self.foes.is_empty() { 0 } else { ms };
        for blow in &mut self.blows {
            blow.age += ms;
        }
        self.blows.retain(|blow| blow.age < BLOW_MS);
    }

    fn waiting(&mut self, ms: u32) -> bool {
        if let Some((card, left)) = self.card {
            self.card = (left > ms).then_some((card, left.saturating_sub(ms)));
            return true;
        }
        let frozen = self.field.freeze > 0;
        self.field.freeze = self.field.freeze.saturating_sub(ms);
        frozen
    }

    fn march(&mut self, ms: u32) {
        for foe in &mut self.foes {
            foe.age += ms;
        }
        self.arrivals(ms);
    }

    fn arrive(&mut self) -> Option<Cue> {
        let there = |foe: &Foe| foe.age >= foe.travel;
        if !self.foes.iter().any(there) {
            return None;
        }
        self.foes.retain(|foe| foe.kind == Kind::Boss || !there(foe));
        self.hurt();
        Some(Cue::Hurt)
    }

    fn hurt(&mut self) {
        self.record.tally.combo = 0;
        self.record.since_mistake = 0;
        self.field.hurt = true;
        self.field.warmth /= 2;
        self.push_back();
        if self.mode == Mode::Real {
            self.record.lives = self.record.lives.saturating_sub(1);
        }
    }

    fn push_back(&mut self) {
        for foe in &mut self.foes {
            foe.age = pushed(foe);
        }
    }
}

const fn pushed(foe: &Foe) -> u32 {
    if foe.age >= foe.travel { 0 } else { foe.age / 2 }
}
