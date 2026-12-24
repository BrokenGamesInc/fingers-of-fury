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

#[doc = "The number of either thumb, after the eight fingers."]
pub const THUMB: u8 = 8;

#[doc = "The finger that types a key, from 0 for the left little finger to 7 for the right one, and 8 for the thumb on the space bar."]
#[must_use]
pub fn finger_of(key: u8) -> u8 {
    if key == b' ' {
        return THUMB;
    }
    let mut entries = text("fingers").split(' ').map(str::as_bytes);
    let found = entries.find(|entry| entry.first() == Some(&key));
    found.and_then(|entry| entry.get(1)).map_or(0, |digit| digit.saturating_sub(b'0'))
}

#[doc = "The rows of letters, from the top."]
pub const ROWS: [&[u8; 10]; 3] = [b"QWERTYUIOP", b"ASDFGHJKL;", b"ZXCVBNM,./"];

fn place_of(key: u8) -> Option<(usize, usize)> {
    let column = |row: &[u8; 10]| row.iter().position(|held| *held == key);
    ROWS.iter().enumerate().find_map(|(row, keys)| column(keys).map(|at| (row, at)))
}

#[doc = "The row a key is in, from 0 at the top."]
#[must_use]
pub fn row_of(key: u8) -> usize {
    place_of(key).map_or(1, |(row, _)| row)
}

#[doc = "The lesson that teaches a key."]
#[must_use]
pub fn lesson_of(key: u8) -> usize {
    (0..lesson_count()).find(|lesson| new_keys(*lesson).contains(&key)).unwrap_or(0)
}

#[doc = "True for two keys a finger could take for each other: side by side, or the same finger of the other hand."]
pub(crate) fn near(one: u8, other: u8) -> bool {
    let (Some(one), Some(other)) = (place_of(one), place_of(other)) else { return false };
    let beside = one.0.abs_diff(other.0) <= 1 && one.1.abs_diff(other.1) <= 1;
    one != other && (beside || (one.0 == other.0 && one.1 + other.1 == 9))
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
