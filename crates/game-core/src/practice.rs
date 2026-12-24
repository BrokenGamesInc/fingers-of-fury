use crate::data::{finger_of, lesson_count, lesson_of, row_of, side_of};
use crate::habits::{Habits, Trace};
use crate::pool::{Lean, Plan, twins};
use crate::{Cabinet, Mode, Trouble};

const WORST: usize = 4;
const TWO_KEYS: usize = 5;
const HEAVIER: u32 = 150;
const MOST_WEIGHT: u32 = 3;

#[doc = "An exercise and a game made for one trouble of one player."]
#[derive(Debug, Clone, Default)]
pub struct Practice {
    #[doc = "What it is for."]
    pub trouble: Trouble,
    #[doc = "The keys it asks for most."]
    pub keys: Vec<u8>,
    #[doc = "The level whose keys it uses."]
    pub level: usize,
    #[doc = "The game that follows the exercise."]
    pub cabinet: Cabinet,
    #[doc = "How it went before: right presses in a hundred, or milliseconds for a slow key."]
    pub before: u32,
}

impl Practice {
    pub(crate) fn new(trouble: Trouble, cabinet: Cabinet, habits: &Habits) -> Self {
        let keys = trouble.keys(habits);
        let level = keys.iter().map(|key| lesson_of(*key)).max().unwrap_or(0);
        let before = trouble.measure(&keys, habits).unwrap_or(0);
        Self { trouble, keys, level, cabinet, before }
    }

    #[doc = "The plan of its game: the keys that still slip weigh more."]
    pub(crate) fn plan(&self, habits: &Habits) -> Plan {
        let keys = self.weighed(habits);
        let jumps = self.trouble == Trouble::Jumps;
        let easy = (self.level / 2).max(if jumps { TWO_KEYS } else { 0 });
        let lean =
            Lean { keys, grade: Some(easy.min(lesson_count() - 1)), jumps, last: Some(self.level) };
        Plan { lesson: self.level, lean, mode: Mode::Real }
    }

    pub(crate) fn weighed(&self, habits: &Habits) -> Vec<u8> {
        let weight = |key: u8| 1 + (habits.key(key).slips() / HEAVIER).min(MOST_WEIGHT);
        self.keys.iter().flat_map(|key| (0..weight(*key)).map(|_| *key)).collect()
    }

    #[doc = "True when a group trains the trouble: both keys of a mixed up pair, or one of the hard keys next to another key."]
    pub(crate) fn serves(&self, group: &[u8]) -> bool {
        let varied = group.iter().any(|key| Some(key) != group.first());
        let has = |key: u8| group.contains(&key);
        match self.trouble {
            Trouble::Swap(one, other) => has(one) && has(other),
            _ => varied && self.keys.iter().any(|key| has(*key)),
        }
    }

    #[doc = "How the same thing went since the practice began, or none when there was too little of it."]
    #[must_use]
    pub fn now(&self, since: &Habits) -> Option<u32> {
        self.trouble.measure(&self.keys, since)
    }
}

impl Trouble {
    #[doc = "The game that asks for this most."]
    #[must_use]
    pub fn cabinet(self) -> Cabinet {
        match self {
            Self::Swap(one, other) if side_of(one) != side_of(other) => Cabinet::Fight,
            Self::Finger(_) | Self::Row(_) => Cabinet::Fight,
            Self::Rush => Cabinet::Maze,
            _ => Cabinet::Raid,
        }
    }

    #[doc = "The keys it is about, the worst first."]
    #[must_use]
    pub fn keys(self, habits: &Habits) -> Vec<u8> {
        match self {
            Self::Swap(one, other) => vec![one, other],
            Self::Miss(key) | Self::Slow(key) => vec![key],
            Self::Finger(finger) => worst(habits, |key| finger_of(key) == finger),
            Self::Row(row) => worst(habits, |key| row_of(key) == usize::from(row)),
            Self::Jumps => paired(habits),
            Self::Rush => worst(habits, |_| true),
        }
    }

    #[doc = "True when it is about time and not about slips."]
    #[must_use]
    pub const fn timed(self) -> bool {
        matches!(self, Self::Slow(_))
    }

    fn measure(self, keys: &[u8], habits: &Habits) -> Option<u32> {
        if let Self::Slow(key) = self {
            let trace = habits.key(key);
            return (trace.timed > 0).then_some(trace.ms);
        }
        let sum = keys.iter().fold(Trace::default(), |sum, key| sum.plus(habits.key(*key)));
        let whole = if self == Self::Jumps { habits.jumps } else { sum };
        (whole.tries() > 0).then(|| whole.hits * 100 / whole.tries())
    }
}

fn worst(habits: &Habits, fits: impl Fn(u8) -> bool) -> Vec<u8> {
    let mut held: Vec<(u8, u32)> = habits
        .traces()
        .filter(|(key, _)| fits(*key))
        .map(|(key, held)| (key, held.slips()))
        .collect();
    held.sort_by_key(|(_, slips)| std::cmp::Reverse(*slips));
    held.into_iter().map(|(key, _)| key).take(WORST).collect()
}

#[doc = "The keys met so far that share a finger with another one."]
fn paired(habits: &Habits) -> Vec<u8> {
    let met: Vec<u8> = habits.traces().map(|(key, _)| key).collect();
    met.iter().copied().filter(|key| met.iter().any(|other| twins(*key, *other))).collect()
}
