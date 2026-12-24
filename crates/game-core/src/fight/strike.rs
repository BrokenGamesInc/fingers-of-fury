use super::{Blow, Fight, Mode, Technique};
use crate::data::near;
use crate::foe::{Foe, Kind};
use crate::{Cue, Key};

const CLOSE: u32 = 750;
const KEY_POINTS: u32 = 50;
const FREEZE_MS: u32 = 60;

impl Fight {
    pub(crate) fn take(&mut self, key: Key) -> Option<Cue> {
        match key {
            Key::Letter(letter) => self.press(letter),
            Key::Space => self.unleash(),
            _ => None,
        }
    }

    fn press(&mut self, key: u8) -> Option<Cue> {
        match self.target(key) {
            Some(at) => Some(self.land(at)),
            None if self.foes.is_empty() => None,
            None => Some(self.whiff(key)),
        }
    }

    fn target(&self, key: u8) -> Option<usize> {
        let open = self.foes.iter().enumerate().filter(|(_, foe)| foe.wants() == Some(key));
        let best = open.max_by_key(|(_, foe)| foe.closeness());
        best.map(|(at, _)| at)
    }

    fn land(&mut self, at: usize) -> Cue {
        self.record.tally.hit();
        let combo = self.record.tally.combo;
        let Some(foe) = self.foes.get_mut(at) else { return Cue::Good };
        let blow = struck(foe, combo);
        let points = self.score_hit(at, blow.closeness);
        self.perform(blow.technique);
        self.blows.push(Blow { points, ..blow });
        if blow.down { Cue::Knockout } else { Cue::Good }
    }

    fn perform(&mut self, technique: Option<Technique>) {
        match technique {
            Some(Technique::Sweep) => self.foes.iter_mut().for_each(thrown_back),
            Some(Technique::Twin) => self.record.rally(0, 1),
            None => {}
        }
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
        self.record.rally(3, fury.min(2));
        self.field.freeze = FREEZE_MS;
        worth(foe.kind)
    }

    #[doc = "The multiplier the running combo earns."]
    #[must_use]
    pub fn multiplier(&self) -> u32 {
        self.record.multiplier()
    }

    #[doc = "The key a wrong press was meant to be, or none when several foes leave that open."]
    fn meant(&self, key: u8) -> Option<u8> {
        let foe = self.nearest()?;
        let close = |foe: &Foe| foe.wants().is_some_and(|wanted| near(wanted, key));
        let only = !self.foes.iter().any(|other| other.wants() != foe.wants() && close(other));
        let clear = self.foes.len() == 1 || foe.done > 0 || (close(foe) && only);
        foe.wants().filter(|_| clear)
    }

    fn whiff(&mut self, key: u8) -> Cue {
        self.record.slip(self.meant(key));
        if self.mode == Mode::Spar || !self.record.drain() {
            return Cue::Wrong;
        }
        self.field.hurt = true;
        Cue::Hurt
    }
}

fn struck(foe: &mut Foe, combo: u32) -> Blow {
    let blow = Blow { key: foe.wants(), ..Blow::on(foe) };
    stagger(foe);
    Blow { down: foe.wants().is_none(), technique: finished(foe, combo), ..blow }
}

#[doc = "The technique of an attacker whose keys were all typed in a row without a slip."]
fn finished(foe: &Foe, combo: u32) -> Option<Technique> {
    let keys = u32::try_from(foe.word.len()).unwrap_or(u32::MAX);
    let clean = foe.wants().is_none() && keys > 1 && combo >= keys;
    match foe.kind {
        Kind::Guard if clean => Some(Technique::Sweep),
        Kind::Dodger if clean => Some(Technique::Twin),
        _ => None,
    }
}

const fn thrown_back(foe: &mut Foe) {
    foe.age = foe.age.saturating_sub(foe.travel / 10);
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
