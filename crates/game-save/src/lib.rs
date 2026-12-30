#![forbid(unsafe_code)]
#![doc = "The save file: best scores, stars and typing habits."]

mod file;
mod place;

pub use crate::file::{load, read, shelve, write};
pub use crate::place::path;

#[doc = "What is kept of a player between games. Scores and stars are held in slots, the first ones being the levels of the first game."]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Progress {
    #[doc = "The best score of each slot."]
    pub best: Vec<u32>,
    #[doc = "The stars of each slot, none until its boss is beaten."]
    pub stars: Vec<u32>,
    #[doc = "A one for each lesson whose test was passed."]
    pub learned: Vec<u32>,
    #[doc = "Typing habits as numbers, opening with how many presses they were learned from."]
    pub habits: Vec<u32>,
    #[doc = "The number of the game played last."]
    pub seat: u32,
    #[doc = "The day of the last lesson learned or warm-up done, counted from 1970."]
    pub warmed: u32,
    #[doc = "What the player turned off: a one for no sound, then a one for no shaking."]
    pub off: Vec<u32>,
}

const LEARNED: &str = "\nlearned";
#[doc = "The slots each game has in the lists of scores and stars."]
const GAME_SLOTS: usize = 32;

fn raise(held: &mut Vec<u32>, (slot, value): (usize, u32)) {
    held.resize(held.len().max(slot + 1), 0);
    if let Some(held) = held.get_mut(slot) {
        *held = value.max(*held);
    }
}

fn raise_all(held: &mut Vec<u32>, others: &[u32]) {
    others.iter().copied().enumerate().for_each(|other| raise(held, other));
}

impl Progress {
    #[doc = "The best score of one slot, zero when it has none."]
    #[must_use]
    pub fn best_of(&self, slot: usize) -> u32 {
        self.best.get(slot).copied().unwrap_or(0)
    }

    #[doc = "Takes in the score of one slot. A best score never falls."]
    pub fn record(&mut self, result: (usize, u32)) {
        raise(&mut self.best, result);
    }

    #[doc = "Joins two saves of one player: every best and star is kept, and the habits learned from more presses."]
    pub(crate) fn joined(mut self, newer: &Self) -> Self {
        raise_all(&mut self.best, &newer.best);
        raise_all(&mut self.stars, &newer.stars);
        raise_all(&mut self.learned, &newer.learned);
        if newer.habits.first() >= self.habits.first() {
            self.habits.clone_from(&newer.habits);
        }
        let (warmed, off) = (self.warmed.max(newer.warmed), newer.off.clone());
        Self { seat: newer.seat, warmed, off, ..self }
    }
}

#[doc = "The progress a saved text holds, or a fresh one when the text is not a save."]
#[must_use]
pub fn decode(text: &str) -> Progress {
    if let Some(learned) = named(text) {
        return Progress { learned, ..Progress::default() };
    }
    let progress = decoded(text);
    if text.contains(LEARNED) { progress } else { credited(progress) }
}

#[doc = "The rows passed by a save that names the lesson to go on with: none, the home row, or the top row too."]
fn named(text: &str) -> Option<Vec<u32>> {
    let rows = match text.split_whitespace().next()? {
        "HomeKeys" => 0,
        "TopRow" => 5,
        "Last" => 10,
        _ => return None,
    };
    Some(vec![1; rows])
}

#[doc = "True for a text that opens like a save of any version."]
pub(crate) fn is_save(text: &str) -> bool {
    let first = text.split_whitespace().next();
    named(text).is_some() || matches!(first, Some("v3" | "v2" | "0" | "1"))
}

#[doc = "A save from before the lessons were marked: the levels beaten in it count as learned."]
fn credited(progress: Progress) -> Progress {
    let mut learned = Vec::new();
    for (slot, stars) in progress.stars.iter().enumerate().filter(|(_, stars)| **stars > 0) {
        raise(&mut learned, (slot % GAME_SLOTS, (*stars).min(1)));
    }
    Progress { learned, ..progress }
}

fn decoded(text: &str) -> Progress {
    let mut lines = text.lines().map(|line| line.trim_end().split(' '));
    let mut first = lines.next().into_iter().flatten();
    match first.next() {
        Some("v3") => lines.fold(Progress::default(), row),
        Some("v2") => second(&numbers(first)),
        Some("1") => second(&[2]),
        _ => Progress::default(),
    }
}

fn numbers<'a>(parts: impl Iterator<Item = &'a str>) -> Vec<u32> {
    parts.map(|part| part.parse().unwrap_or(0)).collect()
}

fn first<'a>(parts: impl Iterator<Item = &'a str>) -> u32 {
    numbers(parts).first().copied().unwrap_or(0)
}

fn row<'a>(progress: Progress, mut parts: impl Iterator<Item = &'a str>) -> Progress {
    match parts.next().unwrap_or_default() {
        "best" => Progress { best: numbers(parts), ..progress },
        "stars" => Progress { stars: numbers(parts), ..progress },
        "learned" => Progress { learned: numbers(parts), ..progress },
        "habits" => Progress { habits: numbers(parts), ..progress },
        "off" => Progress { off: numbers(parts), ..progress },
        name => single(progress, (name, first(parts))),
    }
}

fn single(progress: Progress, (name, number): (&str, u32)) -> Progress {
    match name {
        "seat" => Progress { seat: number, ..progress },
        "warmed" => Progress { warmed: number, ..progress },
        _ => progress,
    }
}

const OLD_LEVELS: u32 = 15;

#[doc = "A save of the second version. It told how many levels were open and knew one game only, so all but the last open level were beaten in it."]
fn second(numbers: &[u32]) -> Progress {
    let (open, best) = numbers.split_first().map_or((1, numbers), |(open, best)| (*open, best));
    let stars = (1..open.min(OLD_LEVELS)).map(|_| 1).collect();
    Progress { best: best.to_vec(), stars, ..Progress::default() }
}

fn rows(progress: &Progress) -> [(&str, &[u32]); 5] {
    [
        ("best", progress.best.as_slice()),
        ("stars", &progress.stars),
        ("learned", &progress.learned),
        ("habits", &progress.habits),
        ("off", &progress.off),
    ]
}

#[doc = "The text a progress saves as."]
#[must_use]
pub fn encode(progress: &Progress) -> String {
    let lists = rows(progress);
    let text =
        lists.iter().fold("v3".to_owned(), |text, (name, held)| line(text + "\n" + name, held));
    let text = line(text + "\nseat", &[progress.seat]);
    line(text + "\nwarmed", &[progress.warmed])
}

fn line(text: String, numbers: &[u32]) -> String {
    numbers.iter().fold(text, |text, number| text + " " + &number.to_string())
}

#[cfg(test)]
mod tests;
