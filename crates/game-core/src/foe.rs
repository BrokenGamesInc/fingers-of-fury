use crate::Side;
use crate::data::{side_of, words_from};
use crate::rng::Rng;

#[doc = "One attacker running at the hero, carrying the keys that knock it out."]
#[derive(Debug, Clone)]
pub struct Foe {
    #[doc = "The side it runs in from."]
    pub side: Side,
    #[doc = "The keys it carries, in order."]
    pub word: Vec<u8>,
    #[doc = "How many of them were already struck."]
    pub done: usize,
    #[doc = "Milliseconds it has been running."]
    pub age: u32,
    #[doc = "Milliseconds it takes to reach the hero."]
    pub travel: u32,
    #[doc = "Its place in the order of arrival, for the front end to stagger labels."]
    pub number: u32,
}

impl Foe {
    #[doc = "The key it waits for."]
    #[must_use]
    pub fn wants(&self) -> Option<u8> {
        self.word.get(self.done).copied()
    }

    #[doc = "How far it has come, in thousandths of the way."]
    #[must_use]
    pub fn closeness(&self) -> u32 {
        (self.age.min(self.travel) * 1000).checked_div(self.travel).unwrap_or(1000)
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Order<'a> {
    pub(crate) keys: &'a [u8],
    pub(crate) length: usize,
}

pub(crate) fn word_for(order: Order<'_>, rng: &mut Rng) -> Vec<u8> {
    let words = words_from(order.keys, order.length);
    if !words.is_empty() && rng.below(3) > 0 {
        return rng.pick(&words).to_vec();
    }
    (0..order.length).map(|_| key_for(order.keys, rng)).collect()
}

fn key_for(keys: &[u8], rng: &mut Rng) -> u8 {
    let newest = keys.get(keys.len().saturating_sub(2)..).unwrap_or(keys);
    if rng.below(3) == 0 { rng.pick(newest) } else { rng.pick(keys) }
}

pub(crate) fn side_for(word: &[u8]) -> Side {
    word.first().map_or(Side::Left, |key| side_of(*key))
}
