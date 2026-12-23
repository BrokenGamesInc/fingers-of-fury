use super::{FOCUS, Fight, Mode, Strike};
use crate::Cue;

impl Fight {
    pub(crate) fn press(&mut self, key: u8) -> Cue {
        match self.target(key) {
            Some(at) => self.land(at),
            None => self.whiff(),
        }
    }

    fn target(&self, key: u8) -> Option<usize> {
        let open = self.foes.iter().enumerate().filter(|(_, foe)| foe.wants() == Some(key));
        let best = open.max_by_key(|(_, foe)| (foe.done > 0, foe.closeness()));
        best.map(|(at, _)| at)
    }

    fn land(&mut self, at: usize) -> Cue {
        self.record.tally.hit();
        let Some(foe) = self.foes.get_mut(at) else { return Cue::Good };
        foe.done += 1;
        if foe.wants().is_some() {
            return Cue::Good;
        }
        self.knock_out(at);
        Cue::Knockout
    }

    fn knock_out(&mut self, at: usize) {
        let foe = self.foes.remove(at);
        let closeness = foe.closeness();
        self.strike = Some(Strike { side: foe.side, closeness, age: 0 });
        self.reward(foe.word.len(), closeness);
    }

    fn reward(&mut self, keys: usize, closeness: u32) {
        self.record.knockouts += 1;
        self.record.focus = (self.record.focus + 3).min(FOCUS);
        self.record.score += self.points(keys, closeness);
        self.field.pace.judge(closeness, self.record.knockouts / 3);
    }

    #[doc = "The multiplier the running combo earns."]
    #[must_use]
    pub fn multiplier(&self) -> u32 {
        1 + (self.record.tally.combo / 8).min(4)
    }

    fn points(&self, keys: usize, closeness: u32) -> u32 {
        let keys = u32::try_from(keys).unwrap_or(1);
        let early = 1000_u32.saturating_sub(closeness) / 20;
        (keys * 10 * keys.min(3) + early) * self.multiplier()
    }

    fn whiff(&mut self) -> Cue {
        let wanted = self.nearest().and_then(crate::Foe::wants);
        self.record.tally.miss(wanted);
        self.penalise();
        self.drain()
    }

    const fn penalise(&mut self) {
        self.record.since_mistake = 0;
        self.record.score = self.record.score.saturating_sub(25);
        self.field.pace.cooler(4);
    }

    fn drain(&mut self) -> Cue {
        if self.mode == Mode::Spar {
            return Cue::Wrong;
        }
        self.record.focus = self.record.focus.saturating_sub(20);
        if self.record.focus > 0 { Cue::Wrong } else { self.exhausted() }
    }

    const fn exhausted(&mut self) -> Cue {
        self.record.focus = FOCUS;
        self.record.lives = self.record.lives.saturating_sub(1);
        Cue::Hurt
    }
}
