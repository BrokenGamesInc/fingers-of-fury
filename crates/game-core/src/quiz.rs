use crate::data::{keys_of, new_keys};
use crate::rng::Rng;
use crate::{Cue, Tally};
use std::collections::BTreeMap;

const PROMPTS: u32 = 14;
const TRIES: u32 = 3;
const PASS: u32 = 80;
#[doc = "The fewest prompts of each new key."]
const LEAST: u32 = 3;

#[doc = "The test of a lesson: find each asked key with no key lit."]
#[derive(Debug, Clone)]
pub struct Quiz {
    #[doc = "The lesson being tested."]
    pub lesson: usize,
    #[doc = "The key asked for."]
    pub wanted: u8,
    #[doc = "Prompts answered."]
    pub asked: u32,
    #[doc = "Wrong presses on this prompt; above zero the finger is shown."]
    pub slips: u32,
    #[doc = "Prompts answered right at the first press."]
    pub first_try: u32,
    #[doc = "Presses so far."]
    pub tally: Tally,
    again: Option<u8>,
    bag: Vec<u8>,
    marks: BTreeMap<u8, (u32, u32)>,
    rng: Rng,
}

impl Quiz {
    pub(crate) fn new(lesson: usize, seed: u64) -> Self {
        let (tally, marks) = (Tally::default(), BTreeMap::new());
        let (wanted, again, bag, rng) = (b'F', None, Vec::new(), Rng::new(seed));
        let (asked, slips, first_try) = (0, 0, 0);
        let mut quiz =
            Self { lesson, wanted, asked, slips, first_try, tally, again, bag, marks, rng };
        quiz.wanted = quiz.fresh();
        quiz
    }

    #[doc = "How many prompts the test asks."]
    #[must_use]
    pub const fn prompts() -> u32 {
        PROMPTS
    }

    #[doc = "How many of them have to be right at the first press."]
    #[must_use]
    pub const fn needed() -> u32 {
        (PROMPTS * PASS).div_ceil(100)
    }

    pub(crate) const fn done(&self) -> bool {
        self.asked >= PROMPTS
    }

    #[doc = "True when enough prompts went right at once, and enough of those of each new key."]
    pub(crate) fn passed(&self) -> bool {
        let known = new_keys(self.lesson).iter().all(|key| self.knows(*key));
        known && self.first_try >= Self::needed()
    }

    #[doc = "The keys that failed the test: the new ones not known yet, or else the one missed most. None when it was passed."]
    pub(crate) fn missed(&self) -> Vec<u8> {
        if self.passed() {
            return Vec::new();
        }
        let mut held = new_keys(self.lesson).to_vec();
        held.retain(|key| !self.knows(*key));
        if held.is_empty() { self.worst().into_iter().collect() } else { held }
    }

    fn worst(&self) -> Option<u8> {
        let marks = self.marks.iter().max_by_key(|(_, (asked, first))| asked - first);
        marks.map(|(key, _)| *key)
    }

    fn knows(&self, key: u8) -> bool {
        let (asked, first) = self.marks.get(&key).copied().unwrap_or_default();
        asked >= LEAST && first * 3 >= asked * 2
    }

    pub(crate) fn press(&mut self, key: u8) -> Cue {
        if key != self.wanted {
            return self.slip();
        }
        self.tally.hit();
        self.next(self.slips == 0);
        Cue::Good
    }

    fn slip(&mut self) -> Cue {
        self.tally.miss(Some(self.wanted));
        self.slips += 1;
        self.again = Some(self.wanted);
        if self.slips >= TRIES {
            self.next(false);
        }
        Cue::Wrong
    }

    fn next(&mut self, first: bool) {
        let mark = self.marks.entry(self.wanted).or_default();
        *mark = (mark.0 + 1, mark.1 + u32::from(first));
        self.first_try += u32::from(first);
        self.asked += 1;
        self.slips = 0;
        self.wanted = self.draw();
    }

    #[doc = "Every other prompt is a new key, and every fourth one a key just missed."]
    fn draw(&mut self) -> u8 {
        if self.asked.is_multiple_of(2) {
            return self.fresh();
        }
        let missed = self.again.take_if(|_| self.asked % 4 == 3);
        missed.unwrap_or_else(|| self.rng.pick(&keys_of(self.lesson)))
    }

    #[doc = "A new key from a bag that holds each of them once, so none is left out."]
    fn fresh(&mut self) -> u8 {
        if self.bag.is_empty() {
            self.bag = new_keys(self.lesson).to_vec();
        }
        let at = self.rng.below(self.bag.len());
        self.bag.swap_remove(at)
    }
}
