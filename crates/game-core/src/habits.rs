use crate::data::{keys_of, lesson_count};
use std::collections::BTreeMap;

const FADE_AT: u32 = 30;
const ALL_FADE_AT: u32 = 120;
const LONGEST_MS: u32 = 2_000;
const TRACE: usize = 5;

#[doc = "How one key, or one kind of move, has gone lately. Old presses fade, so practice shows."]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Trace {
    #[doc = "Right presses."]
    pub hits: u32,
    #[doc = "Presses of another key in its place."]
    pub misses: u32,
    #[doc = "The usual milliseconds from the key before it, inside a run of keys."]
    pub ms: u32,
    #[doc = "How many presses were timed."]
    pub timed: u32,
    #[doc = "Presses ever, which never fade."]
    pub ever: u32,
}

impl Trace {
    #[doc = "Right and wrong presses that still count."]
    #[must_use]
    pub const fn tries(&self) -> u32 {
        self.hits + self.misses
    }

    #[doc = "Wrong presses in a thousand."]
    #[must_use]
    pub fn slips(&self) -> u32 {
        (self.misses * 1000).checked_div(self.tries()).unwrap_or(0)
    }

    pub(crate) const fn plus(self, other: Self) -> Self {
        let (hits, misses) = (self.hits + other.hits, self.misses + other.misses);
        Self { hits, misses, ..self }
    }

    const fn count(&mut self, right: bool) {
        self.ever = self.ever.saturating_add(1);
        if right {
            self.hits += 1;
        } else {
            self.misses += 1;
        }
    }

    const fn time(&mut self, ms: u32) {
        self.timed = if self.timed < 8 { self.timed + 1 } else { 8 };
        self.ms = (self.ms * (self.timed - 1) + ms) / self.timed;
    }

    const fn fades(&mut self, at: u32) -> bool {
        if self.tries() < at {
            return false;
        }
        self.hits /= 2;
        self.misses /= 2;
        true
    }

    const fn row(self) -> [u32; TRACE] {
        [self.hits, self.misses, self.ms, self.timed, self.ever]
    }

    fn of_row(row: &[u32]) -> Self {
        let at = |place: usize, most: u32| row.get(place).copied().unwrap_or(0).min(most);
        let (hits, misses) = (at(0, ALL_FADE_AT), at(1, ALL_FADE_AT));
        let (ms, timed, ever) = (at(2, LONGEST_MS), at(3, 8), at(4, u32::MAX));
        Self { hits, misses, ms, timed, ever }
    }
}

#[doc = "One press the game could judge."]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Press {
    #[doc = "The key it was meant to be."]
    pub(crate) wanted: u8,
    #[doc = "The key it was."]
    pub(crate) key: u8,
    #[doc = "The key before it in the same run of keys, and the milliseconds since."]
    pub(crate) after: Option<(u8, u32)>,
}

#[doc = "What a player finds hard, learned from every press."]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Habits {
    keys: BTreeMap<u8, Trace>,
    swaps: BTreeMap<(u8, u8), u32>,
    #[doc = "Moves from one key to another key of the same finger."]
    pub(crate) jumps: Trace,
    #[doc = "Every other move."]
    pub(crate) steps: Trace,
    #[doc = "Every press, with the mistakes whose target is unclear."]
    pub(crate) all: Trace,
    ever: u32,
}

impl Habits {
    #[doc = "How a key has gone lately."]
    #[must_use]
    pub fn key(&self, key: u8) -> Trace {
        self.keys.get(&key).copied().unwrap_or_default()
    }

    #[doc = "Presses ever."]
    #[must_use]
    pub const fn ever(&self) -> u32 {
        self.ever
    }

    pub(crate) fn traces(&self) -> impl Iterator<Item = (u8, Trace)> {
        self.keys.iter().map(|(key, trace)| (*key, *trace))
    }

    #[doc = "How often one key was pressed for another."]
    pub(crate) fn swapped(&self, wanted: u8, key: u8) -> u32 {
        self.swaps.get(&(wanted, key)).copied().unwrap_or(0)
    }

    pub(crate) fn note(&mut self, press: Press) {
        let right = press.wanted == press.key;
        self.ever = self.ever.saturating_add(1);
        *self.swaps.entry((press.wanted, press.key)).or_default() += u32::from(!right);
        self.count(press.wanted, right);
        if let Some((last, ms)) = press.after {
            self.moved((last, press.wanted), (right, ms));
        }
    }

    #[doc = "Counts a press towards the whole, whatever key it was meant to be."]
    pub(crate) const fn judge(&mut self, right: bool) {
        self.all.count(right);
        self.all.fades(ALL_FADE_AT);
    }

    fn count(&mut self, key: u8, right: bool) {
        let trace = self.keys.entry(key).or_default();
        trace.count(right);
        if trace.fades(FADE_AT) {
            let mine = self.swaps.iter_mut().filter(|((wanted, _), _)| *wanted == key);
            mine.for_each(|(_, count)| *count /= 2);
        }
    }

    fn moved(&mut self, (last, key): (u8, u8), (right, ms): (bool, u32)) {
        let twins = crate::pool::twins(last, key);
        let kind = if twins { &mut self.jumps } else { &mut self.steps };
        kind.count(right);
        kind.fades(FADE_AT);
        if right && ms <= LONGEST_MS {
            kind.time(ms);
            self.keys.entry(key).or_default().time(ms);
        }
    }

    #[doc = "The habits as numbers for a save, with the presses ever first."]
    #[must_use]
    pub fn row(&self) -> Vec<u32> {
        let keys = all_keys().into_iter().map(|key| self.key(key));
        let traces = keys.chain([self.jumps, self.steps, self.all]).flat_map(Trace::row);
        let swaps = self.swaps.iter().filter(|(_, count)| **count > 0);
        let swaps =
            swaps.flat_map(|((wanted, key), count)| [(*wanted).into(), (*key).into(), *count]);
        std::iter::once(self.ever).chain(traces).chain(swaps).collect()
    }

    #[doc = "The habits a save holds; numbers that make no sense are passed over."]
    #[must_use]
    pub fn of_row(row: &[u32]) -> Self {
        let (ever, rest) = row.split_first().map_or((0, row), |(ever, rest)| (*ever, rest));
        let keys = all_keys();
        let (traces, swaps) = rest.split_at(rest.len().min((keys.len() + 3) * TRACE));
        let mut traces = traces.chunks(TRACE).map(Trace::of_row);
        let held = keys.iter().copied().zip(traces.by_ref()).filter(|(_, held)| held.ever > 0);
        let held = held.collect();
        let [jumps, steps, all] = [(); 3].map(|()| traces.next().unwrap_or_default());
        Self { keys: held, swaps: swaps_of(swaps, &keys), jumps, steps, all, ever }
    }
}

fn all_keys() -> Vec<u8> {
    keys_of(lesson_count() - 1)
}

fn swaps_of(row: &[u32], known: &[u8]) -> BTreeMap<(u8, u8), u32> {
    let key = |number: &u32| u8::try_from(*number).ok().filter(|key| known.contains(key));
    let swap = |held: &[u32]| match held {
        [wanted, pressed, count] => Some(((key(wanted)?, key(pressed)?), (*count).min(FADE_AT))),
        _ => None,
    };
    row.chunks(3).filter_map(swap).collect()
}
