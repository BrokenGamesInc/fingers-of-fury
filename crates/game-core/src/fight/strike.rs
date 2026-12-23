use super::{Blow, FOCUS, FURY, Fight, Mode};
use crate::Cue;
use crate::foe::{Foe, Kind};

const CLOSE: u32 = 750;
const KEY_POINTS: u32 = 50;
const FREEZE_MS: u32 = 60;

impl Fight {
    pub(crate) fn press(&mut self, key: u8) -> Option<Cue> {
        match self.target(key) {
            Some(at) => Some(self.land(at)),
            None if self.card.is_some() => None,
            None => Some(self.whiff()),
        }
    }

    fn target(&self, key: u8) -> Option<usize> {
        let open = self.foes.iter().enumerate().filter(|(_, foe)| foe.wants() == Some(key));
        let best = open.max_by_key(|(_, foe)| foe.closeness());
        best.map(|(at, _)| at)
    }

    fn land(&mut self, at: usize) -> Cue {
        self.record.tally.hit();
        let Some(foe) = self.foes.get_mut(at) else { return Cue::Good };
        let (side, closeness, kind) = (foe.side(), foe.closeness(), foe.kind);
        stagger(foe);
        let down = foe.wants().is_none();
        let points = self.score_hit(at, closeness);
        self.blows.push(Blow { side, closeness, kind, points, down, age: 0 });
        if down { Cue::Knockout } else { Cue::Good }
    }

    fn score_hit(&mut self, at: usize, closeness: u32) -> u32 {
        let close = if closeness >= CLOSE { 3 } else { 1 };
        let fallen = self.foes.get(at).is_some_and(|foe| foe.wants().is_none());
        let extra = if fallen { self.fell(at, close) } else { 0 };
        let points = (KEY_POINTS + extra) * close * self.multiplier();
        self.record.gain(points);
        points
    }

    pub(super) fn fell(&mut self, at: usize, fury: u32) -> u32 {
        let foe = self.foes.remove(at);
        self.record.knockouts += 1;
        self.record.focus = (self.record.focus + 3).min(FOCUS);
        self.record.fury = (self.record.fury + fury.min(2)).min(FURY);
        self.field.freeze = FREEZE_MS;
        worth(foe.kind)
    }

    #[doc = "The multiplier the running combo earns."]
    #[must_use]
    pub fn multiplier(&self) -> u32 {
        1 + (self.record.tally.combo / 10).min(4)
    }

    fn whiff(&mut self) -> Cue {
        let wanted = self.nearest().and_then(Foe::wants);
        self.record.tally.miss(wanted);
        self.penalise();
        self.drain()
    }

    const fn penalise(&mut self) {
        self.record.since_mistake = 0;
        self.record.score = self.record.score.saturating_sub(25);
        self.record.fury /= 2;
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

const fn stagger(foe: &mut Foe) {
    foe.done += 1;
    let back = match foe.kind {
        Kind::Dodger => foe.travel / 3,
        Kind::Boss if foe.done.is_multiple_of(4) => foe.travel / 4,
        _ => 0,
    };
    foe.age = foe.age.saturating_sub(back);
}

const fn worth(kind: Kind) -> u32 {
    match kind {
        Kind::Grunt => 50,
        Kind::Runner => 100,
        Kind::Guard | Kind::Dodger => 150,
        Kind::Boss => 2000,
    }
}
