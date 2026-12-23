use crate::Side;
use crate::data::{side_of, words_from};
use crate::rng::Rng;

#[doc = "What sort of attacker it is."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    #[doc = "One key, steady."]
    Grunt,
    #[doc = "One key, fast."]
    Runner,
    #[doc = "Two or three keys of one hand."]
    Guard,
    #[doc = "Leaps to the other side after the first hit."]
    Dodger,
    #[doc = "A long run of keys, pushed back as it is struck."]
    Boss,
}

#[doc = "One attacker coming at the hero, carrying the keys that knock it out."]
#[derive(Debug, Clone)]
pub struct Foe {
    #[doc = "Its sort."]
    pub kind: Kind,
    #[doc = "The keys it carries, in order."]
    pub word: Vec<u8>,
    #[doc = "How many of them were already struck."]
    pub done: usize,
    #[doc = "Milliseconds it has been coming."]
    pub age: u32,
    #[doc = "Milliseconds it takes to reach the hero."]
    pub travel: u32,
    #[doc = "Its place in the order of arrival."]
    pub number: u32,
}

impl Foe {
    #[doc = "The key it waits for."]
    #[must_use]
    pub fn wants(&self) -> Option<u8> {
        self.word.get(self.done).copied()
    }

    #[doc = "The side it stands on: the hand of the wanted key. A boss stays on the right."]
    #[must_use]
    pub fn side(&self) -> Side {
        if self.kind == Kind::Boss {
            return Side::Right;
        }
        self.wants().map_or(Side::Left, side_of)
    }

    #[doc = "How far it has come, in thousandths of the way."]
    #[must_use]
    pub fn closeness(&self) -> u32 {
        (self.age.min(self.travel) * 1000).checked_div(self.travel).unwrap_or(1000)
    }
}

pub(crate) fn word_for(kind: Kind, keys: &[u8], rng: &mut Rng) -> Vec<u8> {
    let first = key_for(keys, rng);
    match kind {
        Kind::Grunt | Kind::Runner | Kind::Boss => vec![first],
        Kind::Guard => guard(first, keys, rng),
        Kind::Dodger => vec![first, rng.pick(&hand(keys, first, false))],
    }
}

fn guard(first: u8, keys: &[u8], rng: &mut Rng) -> Vec<u8> {
    let same = hand(keys, first, true);
    let more = 1 + rng.below(2);
    let rest = (0..more).map(|_| rng.pick(&same));
    std::iter::once(first).chain(rest).collect()
}

fn hand(keys: &[u8], like: u8, same: bool) -> Vec<u8> {
    let fits = |key: &u8| (side_of(*key) == side_of(like)) == same;
    keys.iter().copied().filter(fits).collect()
}

pub(crate) fn phrase(keys: &[u8], length: usize, rng: &mut Rng) -> Vec<u8> {
    let mut held = Vec::new();
    while held.len() < length {
        held.extend(chunk(keys, rng));
    }
    held.truncate(length);
    held
}

fn chunk(keys: &[u8], rng: &mut Rng) -> Vec<u8> {
    let size = 2 + rng.below(3);
    let words = words_from(keys, size);
    if !words.is_empty() {
        return rng.pick(&words).to_vec();
    }
    (0..size).map(|_| key_for(keys, rng)).collect()
}

fn key_for(keys: &[u8], rng: &mut Rng) -> u8 {
    let newest = keys.get(keys.len().saturating_sub(2)..).unwrap_or(keys);
    if rng.below(3) == 0 { rng.pick(newest) } else { rng.pick(keys) }
}
