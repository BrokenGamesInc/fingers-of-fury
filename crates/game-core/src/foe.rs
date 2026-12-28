use crate::Side;
use crate::data::{clean, side_of, words_from};
use crate::pool::Pool;
use crate::rng::Rng;

const LEAPER: usize = 1;
const HIDER: usize = 2;
const SEEN: usize = 6;
const SEEN_OF_HIDER: usize = 3;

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
    #[doc = "True once a wrong key came between its keys."]
    pub slipped: bool,
    #[doc = "Milliseconds it has been coming."]
    pub age: u32,
    #[doc = "Milliseconds it takes to reach the hero."]
    pub travel: u32,
    #[doc = "Its place in the order of arrival."]
    pub number: u32,
    #[doc = "The world it fights in, from 0, which sets the style of a boss."]
    pub world: usize,
}

impl Foe {
    #[doc = "The key it waits for."]
    #[must_use]
    pub fn wants(&self) -> Option<u8> {
        self.word.get(self.done).copied()
    }

    #[doc = "The side it stands on: the hand of the wanted key. A boss stays on the right, but the one of the second world leaps over the hero after every fourth hit."]
    #[must_use]
    pub fn side(&self) -> Side {
        let leapt = self.world == LEAPER && (self.done / 4) % 2 == 1;
        match self.kind {
            Kind::Boss if leapt => Side::Left,
            Kind::Boss => Side::Right,
            _ => self.wants().map_or(Side::Left, side_of),
        }
    }

    #[doc = "The keys a boss shows ahead: the one of the third world hides all but three."]
    #[must_use]
    pub fn ahead(&self) -> &[u8] {
        let seen = if self.world == HIDER { SEEN_OF_HIDER } else { SEEN };
        let rest = self.word.get(self.done..).unwrap_or_default();
        rest.get(..seen).unwrap_or(rest)
    }

    #[doc = "How far it has come, in thousandths of the way."]
    #[must_use]
    pub fn closeness(&self) -> u32 {
        (self.age.min(self.travel) * 1000).checked_div(self.travel).unwrap_or(1000)
    }
}

pub(crate) fn word_for(kind: Kind, pool: &Pool, rng: &mut Rng) -> Vec<u8> {
    let first = pool.draw(rng);
    match kind {
        Kind::Grunt | Kind::Runner | Kind::Boss => vec![first],
        Kind::Guard => guard(first, pool, rng),
        Kind::Dodger => vec![first, pool.among(|key| side_of(key) != side_of(first), rng)],
    }
}

fn guard(first: u8, pool: &Pool, rng: &mut Rng) -> Vec<u8> {
    let drawn = same_hand(first, pool, rng);
    if clean(&drawn) { drawn } else { vec![first] }
}

fn same_hand(first: u8, pool: &Pool, rng: &mut Rng) -> Vec<u8> {
    let mut drawn = vec![first];
    for _ in 0..=rng.below(2) {
        let last = drawn.last().copied().unwrap_or(first);
        drawn.push(beside(last, pool, rng));
    }
    drawn
}

#[doc = "Another key of the same hand, or of the same finger in a run about that."]
fn beside(last: u8, pool: &Pool, rng: &mut Rng) -> u8 {
    let next = pool.follow_jump(last, rng);
    next.unwrap_or_else(|| pool.among(|key| side_of(key) == side_of(last), rng))
}

pub(crate) fn phrase(pool: &Pool, length: usize, rng: &mut Rng) -> Vec<u8> {
    let mut held: Vec<u8> = pool.hot.iter().copied().take(2).collect();
    while held.len() < length {
        grow(&mut held, pool, rng);
    }
    held.truncate(length);
    held
}

fn grow(held: &mut Vec<u8>, pool: &Pool, rng: &mut Rng) {
    let mut more = held.clone();
    more.extend(chunk(pool, rng));
    more.extend(extra(pool, rng));
    if clean(&more) {
        *held = more;
    }
}

fn extra(pool: &Pool, rng: &mut Rng) -> Option<u8> {
    let owed = |key: &u8| !key.is_ascii_alphabetic() || pool.hot.contains(key);
    let keys: Vec<u8> = pool.keys.iter().copied().filter(owed).collect();
    let from = Pool { keys, ..pool.clone() };
    (rng.below(3) == 0).then(|| from.draw(rng))
}

fn chunk(pool: &Pool, rng: &mut Rng) -> Vec<u8> {
    let size = 2 + rng.below(5);
    let words = if pool.practice { pool.words(size) } else { words_from(&pool.keys, size) };
    if !words.is_empty() {
        let from = favoured(words, pool, rng);
        return rng.pick(&from).to_vec();
    }
    pool.chain(size, rng)
}

fn favoured<'a>(words: Vec<&'a [u8]>, pool: &Pool, rng: &mut Rng) -> Vec<&'a [u8]> {
    let with: Vec<&[u8]> = words.iter().copied().filter(|word| pool.warms(word)).collect();
    if with.is_empty() || (rng.below(2) == 0 && !pool.practice) { words } else { with }
}
