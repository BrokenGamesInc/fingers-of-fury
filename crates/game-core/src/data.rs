use crate::Side;

const DATA: &str = include_str!("../data/game.txt");

#[doc = "The text the data file holds under a name, or nothing for an unknown name."]
#[must_use]
pub fn text(name: &str) -> &'static str {
    let mut lines = DATA.lines().filter_map(|line| line.split_once('='));
    lines.find(|(held, _)| *held == name).map_or("", |(_, value)| value)
}

#[doc = "How many lessons there are."]
#[must_use]
pub fn lesson_count() -> usize {
    text("lessons").split(' ').count()
}

#[doc = "How many levels share a world."]
pub const WORLD: usize = 5;

#[doc = "The two keys one lesson adds."]
#[must_use]
pub fn new_keys(lesson: usize) -> &'static [u8] {
    text("lessons").split(' ').nth(lesson).unwrap_or("").as_bytes()
}

#[doc = "Every key learned up to and including one lesson."]
#[must_use]
pub fn keys_of(lesson: usize) -> Vec<u8> {
    (0..=lesson).flat_map(|at| new_keys(at).iter().copied()).collect()
}

#[doc = "The finger that types a key, from 0 for the left little finger to 7 for the right one."]
#[must_use]
pub fn finger_of(key: u8) -> u8 {
    let mut entries = text("fingers").split(' ').map(str::as_bytes);
    let found = entries.find(|entry| entry.first() == Some(&key));
    found.and_then(|entry| entry.get(1)).map_or(0, |digit| digit.saturating_sub(b'0'))
}

pub(crate) fn side_of(key: u8) -> Side {
    if finger_of(key) < 4 { Side::Left } else { Side::Right }
}

pub(crate) fn clean(word: &[u8]) -> bool {
    let held = |bad: &[u8]| word.windows(bad.len()).any(|part| part == bad);
    !text("avoid").split(',').map(str::as_bytes).any(held)
}

pub(crate) fn words_from(keys: &[u8], length: usize) -> Vec<&'static [u8]> {
    let fits = |word: &&[u8]| word.len() == length && word.iter().all(|key| keys.contains(key));
    text("words").split(',').map(str::as_bytes).filter(fits).collect()
}
