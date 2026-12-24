use crate::Mode;
use crate::data::{finger_of, keys_of, new_keys, words_from};
use crate::rng::Rng;

const THIRDS: usize = 3;

#[doc = "What a run leans on besides the new keys of its level."]
#[derive(Debug, Clone, Default)]
pub(crate) struct Lean {
    #[doc = "The keys to ask for more often. A key may be named more than once to weigh more."]
    pub(crate) keys: Vec<u8>,
    #[doc = "The difficulty of a made to measure run, or none in an ordinary one."]
    pub(crate) grade: Option<usize>,
    #[doc = "True to follow a key with another one of the same finger."]
    pub(crate) jumps: bool,
    #[doc = "The level a run ends with, or none for one that goes on to the end of the game."]
    pub(crate) last: Option<usize>,
}

impl Lean {
    pub(crate) const fn practice(&self) -> bool {
        self.grade.is_some()
    }

    #[doc = "The keys a run made to measure is about, or none in an ordinary one."]
    pub(crate) fn about(&self) -> Option<Vec<u8>> {
        let mut keys = self.keys.clone();
        keys.dedup();
        self.grade.map(|_| keys)
    }

    #[doc = "The difficulty at a level: its own number unless the run is made to measure."]
    pub(crate) fn grade_at(&self, level: usize) -> usize {
        self.grade.unwrap_or(level)
    }

    pub(crate) fn pool(&self, level: usize) -> Pool {
        let keys = keys_of(level);
        let known = self.keys.iter().copied().filter(|key| keys.contains(key));
        let fresh = if self.practice() { &[] } else { new_keys(level) };
        let hot = fresh.iter().copied().chain(known).collect();
        Pool { keys, hot, practice: self.practice(), jumps: self.jumps }
    }
}

#[doc = "The level a run starts from and what it leans on."]
#[derive(Debug, Clone, Default)]
pub(crate) struct Plan {
    pub(crate) lesson: usize,
    pub(crate) lean: Lean,
    pub(crate) mode: Mode,
}

#[doc = "The keys a run draws from, and the ones it asks for more often."]
#[derive(Debug, Clone)]
pub(crate) struct Pool {
    pub(crate) keys: Vec<u8>,
    pub(crate) hot: Vec<u8>,
    pub(crate) practice: bool,
    pub(crate) jumps: bool,
}

impl Pool {
    const fn odds(&self) -> usize {
        if self.practice { 2 } else { 1 }
    }

    pub(crate) fn draw(&self, rng: &mut Rng) -> u8 {
        let hot = rng.below(THIRDS) < self.odds() && !self.hot.is_empty();
        rng.pick(if hot { &self.hot } else { &self.keys })
    }

    #[doc = "The next key of a code: any key in an ordinary run."]
    pub(crate) fn follow(&self, last: Option<u8>, rng: &mut Rng) -> u8 {
        if let Some(key) = last.and_then(|last| self.follow_jump(last, rng)) {
            return key;
        }
        if self.practice { self.draw(rng) } else { rng.pick(&self.keys) }
    }

    #[doc = "Another key of the same finger, in a run about that."]
    pub(crate) fn follow_jump(&self, last: u8, rng: &mut Rng) -> Option<u8> {
        let mut near = self.keys.clone();
        near.retain(|key| self.jumps && twins(last, *key));
        (!near.is_empty()).then(|| rng.pick(&near))
    }

    #[doc = "A string of keys, each one drawn after the last."]
    pub(crate) fn chain(&self, length: usize, rng: &mut Rng) -> Vec<u8> {
        let mut keys: Vec<u8> = Vec::new();
        while keys.len() < length {
            keys.push(self.next(keys.last().copied(), rng));
        }
        keys
    }

    fn next(&self, last: Option<u8>, rng: &mut Rng) -> u8 {
        if self.practice && last.is_some() { self.follow(last, rng) } else { self.draw(rng) }
    }

    #[doc = "A key that fits a rule, more often a hot one in a run made to measure."]
    pub(crate) fn among(&self, fits: impl Fn(u8) -> bool, rng: &mut Rng) -> u8 {
        let held =
            |from: &[u8]| -> Vec<u8> { from.iter().copied().filter(|key| fits(*key)).collect() };
        let hot = if self.practice { held(&self.hot) } else { Vec::new() };
        let warm = !hot.is_empty() && rng.below(THIRDS) < self.odds();
        rng.pick(&if warm { hot } else { held(&self.keys) })
    }

    #[doc = "The words the keys spell; in a run made to measure only those with a hot key."]
    pub(crate) fn words(&self, length: usize) -> Vec<&'static [u8]> {
        let mut words = words_from(&self.keys, length);
        if self.practice {
            words.retain(|word| self.warms(word));
        }
        words
    }

    #[doc = "True for a word worth asking for: one with a hot key, or with two keys of one finger in a row in a run about that."]
    pub(crate) fn warms(&self, word: &[u8]) -> bool {
        if self.jumps {
            return word.windows(2).any(|pair| matches!(pair, [one, other] if twins(*one, *other)));
        }
        word.iter().any(|key| self.hot.contains(key))
    }
}

#[doc = "True for two different keys of one finger."]
pub(crate) fn twins(one: u8, other: u8) -> bool {
    one != other && finger_of(one) == finger_of(other)
}
