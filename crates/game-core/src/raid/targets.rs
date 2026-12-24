use super::{FEET, Flyer, LINE, Mood, Raid, Raider, Rank};
use crate::Cue;
use crate::codes::{Coded, shown};
use crate::run::Run;
use crate::spark::{Burst, Spot};

const LOW: i32 = 100_000;
const REACH: i32 = 14_000;

impl Coded for Raid {
    #[doc = "Every code in sight: raiders first, then bombs, then the lantern."]
    fn codes(&self) -> Vec<Vec<u8>> {
        let raiders = self.raiders.iter().map(|held| shown(&held.code));
        let flyers = self.bombs.iter().chain(&self.lantern);
        raiders.chain(flyers.map(|held| held.code.clone())).collect()
    }

    fn buffer(&mut self) -> &mut Vec<u8> {
        &mut self.typed
    }

    fn reach(&mut self, at: usize, run: &mut Run) -> Cue {
        run.record.rally(2, 1);
        match at.checked_sub(self.raiders.len()) {
            None => self.hit_raider(at, run),
            Some(at) => self.flyer(at).map_or(Cue::Good, |held| self.burst(&held, run)),
        }
    }
}

impl Raid {
    fn flyer(&mut self, at: usize) -> Option<Flyer> {
        let bomb = (at < self.bombs.len()).then(|| self.bombs.remove(at));
        bomb.or_else(|| self.lantern.take())
    }

    fn burst(&mut self, held: &Flyer, run: &mut Run) -> Cue {
        self.aim(held.at);
        let bonus = held.at.1 < LOW / 2;
        run.win(held.at, (Burst::Gift, if bonus { 1000 } else { 100 }));
        run.record.rally(0, if bonus { 6 } else { 0 });
        if bonus { Cue::Gift } else { Cue::Break }
    }

    const fn aim(&mut self, at: Spot) {
        self.throw = Some((at, 0));
        self.goal = at.0;
    }

    fn hit_raider(&mut self, at: usize, run: &mut Run) -> Cue {
        let Some((spot, fell)) = self.raiders.get_mut(at).map(struck) else { return Cue::Good };
        self.aim(spot);
        if fell {
            return self.knock_out(at, run);
        }
        run.win(spot, (Burst::Hit, 50));
        self.name(at, run);
        Cue::Good
    }

    fn knock_out(&mut self, at: usize, run: &mut Run) -> Cue {
        let held = self.raiders.remove(at);
        reward(&held, run);
        self.wake(run);
        Cue::Knockout
    }

    pub(super) fn sweep(&mut self, run: &mut Run) {
        self.bombs.clear();
        let awake = (0..).zip(&self.raiders).filter(|(_, held)| !held.code.is_empty());
        let awake: Vec<usize> = awake.map(|(at, _)| at).collect();
        for at in awake.into_iter().rev() {
            self.hit_raider_quietly(at, run);
        }
        self.wake(run);
    }

    fn hit_raider_quietly(&mut self, at: usize, run: &mut Run) {
        let held = self.raiders.remove(at);
        run.win(held.at, (Burst::Down, 100));
    }

    #[doc = "What should be shot first: what falls on the hero, then the lowest raider."]
    fn urgency(&self) -> Vec<(i32, Vec<u8>)> {
        let raiders = self.raiders.iter().filter(|held| !held.code.is_empty());
        let raiders = raiders.map(|held| (danger(held), held.code.clone()));
        let bombs = self.bombs.iter().map(|bomb| (self.threat(bomb), bomb.code.clone()));
        let lantern = self.lantern.iter().map(|held| (LOW, held.code.clone()));
        raiders.chain(bombs).chain(lantern).collect()
    }

    const fn threat(&self, bomb: &Flyer) -> i32 {
        let near = (bomb.at.0 - self.hero).abs() <= REACH;
        if near { bomb.at.1 + FEET } else { bomb.at.1 / 4 }
    }

    pub(super) fn next_key(&self) -> Option<u8> {
        let held = self.urgency();
        let going = held.iter().filter(|(_, code)| code.starts_with(&self.typed));
        going.max_by_key(|(danger, _)| *danger)?.1.get(self.typed.len()).copied()
    }
}

const fn danger(held: &Raider) -> i32 {
    match held.mood {
        Mood::Marching => held.at.1,
        Mood::Swooping(..) => held.at.1 + LINE,
    }
}

#[doc = "Takes a hit off a raider and says where it was and whether it fell."]
fn struck(held: &mut Raider) -> (Spot, bool) {
    held.hits = held.hits.saturating_sub(1);
    held.code.clear();
    (held.at, held.hits == 0)
}

const fn worth(rank: Rank) -> u32 {
    match rank {
        Rank::Kite => 100,
        Rank::Crow | Rank::Scale => 150,
        Rank::Oni => 250,
    }
}

fn reward(held: &Raider, run: &mut Run) {
    let close = held.mood != Mood::Marching && held.at.1 >= LOW;
    run.record.rally(0, u32::from(close));
    let (burst, times) = if close { (Burst::Close, 3) } else { (Burst::Down, 1) };
    run.win(held.at, (burst, worth(held.rank) * times));
    run.record.knockouts += u32::from(close);
}
