use crate::data::{finger_of, row_of};
use crate::habits::{Habits, Trace};
use std::collections::{BTreeMap, BTreeSet};

#[doc = "Presses before anything is said about a player."]
pub const ENOUGH: u32 = 60;
const SHOWN: usize = 3;
const FEW: u32 = 10;
const FEWEST_SLIPS: u32 = 3;
const OFTEN: u32 = 100;
const EVERYWHERE: u32 = 150;
const TIMED: u32 = 6;
const LEAST: u32 = 20;

#[doc = "One thing a player finds hard."]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Trouble {
    #[doc = "Two keys pressed for each other."]
    Swap(u8, u8),
    #[doc = "A key often missed."]
    Miss(u8),
    #[doc = "A key that takes longer than the player's others."]
    Slow(u8),
    #[doc = "A finger that misses on more than one of its keys."]
    Finger(u8),
    #[doc = "A row that misses on several of its keys."]
    Row(u8),
    #[doc = "One finger hitting two keys in a row."]
    Jumps,
    #[doc = "Slips on every key alike: typing faster than the fingers know."]
    #[default]
    Rush,
}

#[doc = "A trouble and what it costs, in slips a thousand presses or the like."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finding {
    #[doc = "What is hard."]
    pub trouble: Trouble,
    #[doc = "How much it costs; more is worse."]
    pub cost: u32,
}

type Found = (Finding, Vec<u8>);

impl Habits {
    #[doc = "What the player finds hardest, worst first. Empty until there are enough presses to tell."]
    #[must_use]
    pub fn findings(&self) -> Vec<Finding> {
        if self.ever() < ENOUGH {
            return Vec::new();
        }
        let mut held: Vec<Finding> = self.unsorted().into_iter().map(|(held, _)| held).collect();
        held.sort_by_key(|held| std::cmp::Reverse(held.cost));
        held.truncate(SHOWN);
        held
    }

    #[doc = "Every trouble once: a slip already told by a pair, a row or a finger is not told again by its key."]
    fn unsorted(&self) -> Vec<Found> {
        let mut found = self.swaps(true);
        found.extend(self.groups(row_number, (3, Trouble::Row)));
        found.extend(self.groups(finger_of, (2, Trouble::Finger)));
        found.extend(self.swaps(false).into_iter().chain(self.missed()).chain(self.slow()));
        if found.is_empty() {
            found.extend(self.rushed().or_else(|| self.jumpy()));
        }
        untangled(found)
    }

    fn total(&self) -> Trace {
        self.traces().fold(Trace::default(), |sum, (_, trace)| sum.plus(trace))
    }

    fn stands_out(&self, part: Trace) -> bool {
        let total = self.total();
        let (hits, misses) = (total.hits - part.hits, total.misses - part.misses);
        worse(part, Trace { hits, misses, ..part })
    }

    fn missed(&self) -> impl Iterator<Item = Found> {
        let bad = self.traces().filter(|(_, trace)| self.stands_out(*trace));
        bad.map(|(key, trace)| found(Trouble::Miss(key), trace.slips(), vec![key]))
    }

    #[doc = "Pairs of keys taken for each other, or with one mostly pressed for the other."]
    fn swaps(&self, mutual: bool) -> Vec<Found> {
        let keys: Vec<u8> = self.traces().map(|(key, _)| key).collect();
        let after = |one: u8| keys.iter().copied().filter(move |other| *other > one);
        let pairs = keys.iter().flat_map(|one| after(*one).map(|other| (*one, other)));
        pairs.filter_map(|pair| self.swap(pair, mutual)).collect()
    }

    fn swap(&self, (one, other): (u8, u8), mutual: bool) -> Option<Found> {
        let ways = [self.swapped(one, other), self.swapped(other, one)];
        let both = self.key(one).plus(self.key(other));
        let (times, meant) = (ways.iter().sum::<u32>(), ways.iter().all(|way| *way > 1) == mutual);
        let share = if mutual { 2 } else { 3 };
        let mostly = meant && times > FEWEST_SLIPS && times * 4 >= both.misses * share;
        let cost = both.slips();
        (mostly && self.stands_out(both))
            .then(|| found(Trouble::Swap(one, other), cost, vec![one, other]))
    }

    fn groups(
        &self,
        of: impl Fn(u8) -> u8,
        (least, name): (usize, impl Fn(u8) -> Trouble),
    ) -> Vec<Found> {
        let mut groups: BTreeMap<u8, Vec<(u8, Trace)>> = BTreeMap::new();
        for (key, trace) in self.traces().filter(|(_, trace)| trace.tries() >= FEW / 2) {
            groups.entry(of(key)).or_default().push((key, trace));
        }
        groups.into_iter().filter_map(|(at, held)| self.group(&held, (least, name(at)))).collect()
    }

    fn group(&self, held: &[(u8, Trace)], (least, name): (usize, Trouble)) -> Option<Found> {
        let bad = held.iter().filter(|(_, trace)| trace.slips() >= OFTEN * 4 / 5).count();
        let sum = held.iter().fold(Trace::default(), |sum, (_, trace)| sum.plus(*trace));
        let whole = bad >= least && bad * 2 >= held.len() && self.stands_out(sum);
        whole.then(|| found(name, sum.slips(), held.iter().map(|(key, _)| *key).collect()))
    }

    #[doc = "Keys that take half as long again as the player's middle key."]
    fn slow(&self) -> impl Iterator<Item = Found> {
        let timed: Vec<(u8, u32)> = self
            .traces()
            .filter(|(_, trace)| trace.timed >= TIMED)
            .map(|(key, trace)| (key, trace.ms))
            .collect();
        let usual = median(timed.iter().map(|(_, ms)| *ms).collect());
        let late = timed.into_iter().filter(move |(_, ms)| usual > 0 && *ms * 2 >= usual * 3);
        late.map(move |(key, ms)| found(Trouble::Slow(key), ms * 250 / usual - 250, vec![key]))
    }

    fn jumpy(&self) -> Option<Found> {
        let (jumps, steps) = (self.jumps, self.steps);
        let timed = jumps.timed >= TIMED && steps.timed >= TIMED;
        let slow = timed && jumps.ms * 10 >= steps.ms * 17;
        let cost = jumps.slips().max(OFTEN);
        (slow || worse(jumps, steps)).then(|| found(Trouble::Jumps, cost, Vec::new()))
    }

    fn rushed(&self) -> Option<Found> {
        let slips = self.all.slips();
        (slips >= EVERYWHERE).then(|| found(Trouble::Rush, slips, Vec::new()))
    }
}

#[doc = "True when some presses slip often, half as often again as the rest, and by more than chance."]
fn worse(part: Trace, rest: Trace) -> bool {
    part.tries() >= FEW
        && part.misses >= FEWEST_SLIPS
        && part.slips() >= OFTEN.max(rest.slips() * 3 / 2)
        && beyond_chance(part, rest.slips().clamp(LEAST, 999))
}

#[doc = "True when there are more slips than three standard deviations over what a rate in a thousand gives."]
fn beyond_chance(part: Trace, rate: u32) -> bool {
    let (tries, rate) = (u64::from(part.tries()), u64::from(rate));
    let excess = (u64::from(part.misses) * 1000).saturating_sub(tries * rate);
    excess * excess >= 9 * tries * rate * (1000 - rate)
}

const fn found(trouble: Trouble, cost: u32, keys: Vec<u8>) -> Found {
    (Finding { trouble, cost }, keys)
}

fn row_number(key: u8) -> u8 {
    u8::try_from(row_of(key)).unwrap_or(1)
}

fn keys_in(found: &[Found]) -> BTreeSet<u8> {
    found.iter().flat_map(|(_, keys)| keys.iter().copied()).collect()
}

#[doc = "Drops what an earlier trouble already told."]
fn untangled(found: Vec<Found>) -> Vec<Found> {
    let mut kept: Vec<Found> = Vec::new();
    for (finding, keys) in found {
        let told = keys_in(&kept);
        if !keys.iter().any(|key| told.contains(key)) {
            kept.push((finding, keys));
        }
    }
    kept
}

fn median(mut held: Vec<u32>) -> u32 {
    held.sort_unstable();
    if held.len() < 3 { 0 } else { held.get(held.len() / 2).copied().unwrap_or(0) }
}
