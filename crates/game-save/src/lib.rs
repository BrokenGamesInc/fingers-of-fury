#![forbid(unsafe_code)]
#![doc = "The save file: how many lessons are open and the best score of each."]

mod file;
mod place;

pub use crate::file::{read, write};
pub use crate::place::path;

#[doc = "How far a player has got."]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    #[doc = "How many lessons are open."]
    pub unlocked: usize,
    #[doc = "The best real fight score of each lesson."]
    pub best: Vec<u32>,
}

impl Default for Progress {
    fn default() -> Self {
        Self { unlocked: 1, best: Vec::new() }
    }
}

impl Progress {
    #[doc = "The best score of one lesson, zero when it has none."]
    #[must_use]
    pub fn best_of(&self, lesson: usize) -> u32 {
        self.best.get(lesson).copied().unwrap_or(0)
    }

    #[doc = "Takes in one result: an opened lesson stays open and a best score never falls."]
    pub fn record(&mut self, unlocked: usize, result: (usize, u32)) {
        let (lesson, score) = result;
        self.unlocked = self.unlocked.max(unlocked);
        self.best.resize(self.best.len().max(lesson + 1), 0);
        if let Some(best) = self.best.get_mut(lesson) {
            *best = score.max(*best);
        }
    }
}

#[doc = "The progress a saved text holds, or a fresh one when the text is not a save."]
#[must_use]
pub fn decode(text: &str) -> Progress {
    let mut parts = text.split_whitespace();
    match parts.next() {
        Some("v2") => current(parts.map(|part| part.parse().unwrap_or(0))),
        Some("1") => Progress { unlocked: 2, best: Vec::new() },
        _ => Progress::default(),
    }
}

fn current(mut numbers: impl Iterator<Item = u32>) -> Progress {
    let unlocked = numbers.next().and_then(|number| usize::try_from(number).ok());
    Progress { unlocked: unlocked.unwrap_or(1).max(1), best: numbers.collect() }
}

#[doc = "The text a progress saves as."]
#[must_use]
pub fn encode(progress: &Progress) -> String {
    let best = progress.best.iter().map(|score| format!(" {score}"));
    format!("v2 {}{}", progress.unlocked, best.collect::<String>())
}

#[cfg(test)]
mod tests;
