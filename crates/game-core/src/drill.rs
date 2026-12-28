use crate::data::{clean, keys_of, lesson_count, text};
use crate::pool::{Lean, Pool};
use crate::practice::Practice;
use crate::rng::Rng;
use crate::{Cue, Habits, Tally, Trouble};

const GOAL: u32 = 3;
const MOST_LINES: u32 = 8;
const GROUPS: usize = 4;
const SHORTEST: usize = 3;
const LONGEST: usize = 5;
const DRAWS: usize = 40;
const SENTENCES: usize = 3;
const HOME_ROW: usize = 4;

fn sentences(known: &[u8]) -> Vec<&'static str> {
    let fits = |line: &&str| line.bytes().all(|key| key == b' ' || known.contains(&key));
    text("scrolls").split('|').filter(fits).collect()
}

#[doc = "The keys of the newest lesson learned, or none once every lesson is."]
fn newest(known: &[u8]) -> &[u8] {
    let all = keys_of(lesson_count() - 1).len();
    if known.len() < all { known.rchunks(2).next().unwrap_or_default() } else { &[] }
}

#[doc = "Takes out one of the sentences that hold a key, when any does."]
fn taken(held: &mut Vec<&'static str>, key: u8, rng: &mut Rng) -> Option<&'static str> {
    let holds = |at: &usize| held.get(*at).is_some_and(|line| line.as_bytes().contains(&key));
    let fit: Vec<usize> = (0..held.len()).filter(holds).collect();
    (!fit.is_empty()).then(|| held.swap_remove(rng.pick(&fit)))
}

#[doc = "Three sentences, with one for each of these keys that any of them holds."]
fn chosen(mut held: Vec<&'static str>, keys: &[u8], rng: &mut Rng) -> Vec<&'static str> {
    let mut sentences: Vec<_> = keys.iter().filter_map(|key| taken(&mut held, *key, rng)).collect();
    while sentences.len() < SENTENCES {
        sentences.push(held.swap_remove(rng.below(held.len())));
    }
    sentences
}

#[doc = "A typing exercise made for one trouble. Every new line is written from how the last ones went."]
#[derive(Debug, Clone, Default)]
pub struct Drill {
    #[doc = "What the exercise is for."]
    pub trouble: Trouble,
    #[doc = "The keys to type, with the space bar between the groups."]
    pub line: Vec<u8>,
    #[doc = "How far along the line the player is."]
    pub at: usize,
    #[doc = "Wrong presses on this key; above zero the finger is shown."]
    pub slips: u32,
    #[doc = "Lines typed."]
    pub lines: u32,
    #[doc = "Lines typed with one slip at most. Three end the exercise."]
    pub clean: u32,
    #[doc = "Presses so far."]
    pub tally: Tally,
    #[doc = "True for a scroll of sentences instead of an exercise."]
    pub scroll: bool,
    #[doc = "True for a scroll that has no key the player still has to learn."]
    pub known: bool,
    sentences: Vec<&'static str>,
    practice: Practice,
    slipped: u32,
    length: usize,
    rng: Rng,
}

impl Drill {
    pub(crate) fn new(practice: &Practice, habits: &Habits, seed: u64) -> Self {
        let (trouble, practice, rng) = (practice.trouble, practice.clone(), Rng::new(seed));
        let mut drill = Self { trouble, practice, length: SHORTEST, rng, ..Self::default() };
        drill.write(habits);
        drill
    }

    #[doc = "A scroll of sentences that need no other keys than these, or the easiest ones when there are none."]
    pub(crate) fn scroll(keys: &[u8], seed: u64) -> Self {
        let (mut rng, mut held) = (Rng::new(seed), sentences(keys));
        let known = held.len() >= SENTENCES;
        if !known {
            held = sentences(&keys_of(HOME_ROW));
        }
        let new_keys = newest(if known { keys } else { &[] });
        let sentences = chosen(held, new_keys, &mut rng);
        Self { scroll: true, known, sentences, rng, ..Self::default() }.opened()
    }

    fn opened(mut self) -> Self {
        self.line = self.sentence();
        self
    }

    #[doc = "Clean lines the exercise asks for."]
    #[must_use]
    pub const fn goal() -> u32 {
        GOAL
    }

    #[doc = "The key to press."]
    #[must_use]
    pub fn wanted(&self) -> Option<u8> {
        self.line.get(self.at).copied()
    }

    #[doc = "The key before it, unless a group has just begun."]
    pub(crate) fn midway(&self) -> Option<u8> {
        let last = self.line.get(self.at.checked_sub(1)?).copied();
        last.filter(|key| *key != b' ')
    }

    pub(crate) const fn done(&self) -> bool {
        if self.scroll {
            self.sentences.is_empty() && self.lines >= GOAL
        } else {
            self.clean >= GOAL || self.lines >= MOST_LINES
        }
    }

    pub(crate) fn press(&mut self, key: u8) -> Cue {
        if self.wanted() == Some(key) {
            return self.go_on();
        }
        self.tally.miss(self.wanted().filter(|key| *key != b' '));
        self.slips += 1;
        self.slipped += 1;
        Cue::Wrong
    }

    fn go_on(&mut self) -> Cue {
        self.tally.hit();
        self.slips = 0;
        self.at += 1;
        if self.at < self.line.len() { Cue::Good } else { self.end_line() }
    }

    fn end_line(&mut self) -> Cue {
        let clean = self.slipped <= 1;
        self.lines += 1;
        self.clean += u32::from(clean);
        let length = if clean { self.length + 1 } else { self.length.saturating_sub(1) };
        self.length = length.clamp(SHORTEST, LONGEST);
        Cue::Clear
    }

    #[doc = "True once a line is typed and the next one is owed."]
    pub(crate) const fn owes(&self) -> bool {
        self.at >= self.line.len() && !self.done()
    }

    pub(crate) fn write(&mut self, habits: &Habits) {
        self.line = if self.scroll { self.sentence() } else { self.exercise(habits) };
        (self.at, self.slips, self.slipped) = (0, 0, 0);
    }

    fn sentence(&mut self) -> Vec<u8> {
        self.sentences.pop().unwrap_or_default().as_bytes().to_vec()
    }

    fn exercise(&mut self, habits: &Habits) -> Vec<u8> {
        let keys = self.practice.weighed(habits);
        let jumps = self.trouble == Trouble::Jumps;
        let pool = Lean { keys, grade: Some(0), jumps, last: None }.pool(self.practice.level);
        let groups: Vec<Vec<u8>> = (0..GROUPS).map(|_| self.group(&pool)).collect();
        groups.join(&b' ')
    }

    fn group(&mut self, pool: &Pool) -> Vec<u8> {
        let words = pool.words(self.length);
        if !words.is_empty() && self.rng.below(2) == 0 {
            return self.rng.pick(&words).to_vec();
        }
        let mut drawn = (0..DRAWS).map(|_| pool.chain(self.length, &mut self.rng));
        let fit = drawn.find(|drawn| clean(drawn) && self.practice.serves(drawn));
        fit.unwrap_or_else(|| self.practice.keys.clone())
    }
}
