#![forbid(unsafe_code)]
#![doc = "The save file: whether the first lesson is passed and the best percentage reached."]

mod file;
mod place;

pub use crate::file::{read, write};
pub use crate::place::path;

#[doc = "How far a player has got."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progress {
    #[doc = "True once the first lesson was passed."]
    pub passed: bool,
    #[doc = "The best percentage of stars caught."]
    pub best: u32,
}

impl Progress {
    #[doc = "The progress after one more result: a pass is never lost and the best never falls."]
    #[must_use]
    pub fn with(self, passed: bool, percent: u32) -> Self {
        Self { passed: self.passed || passed, best: self.best.max(percent) }
    }
}

#[doc = "The progress a saved text holds, or a fresh one when the text is not a save."]
#[must_use]
pub fn decode(text: &str) -> Progress {
    let mut parts = text.split_whitespace();
    let passed = match parts.next() {
        Some("0") => false,
        Some("1") => true,
        _ => return Progress::default(),
    };
    let best = parts.next().and_then(|part| part.parse().ok()).unwrap_or(0_u32);
    Progress { passed, best: best.min(100) }
}

#[doc = "The text a progress saves as."]
#[must_use]
pub fn encode(progress: Progress) -> String {
    format!("{} {}", u8::from(progress.passed), progress.best)
}

#[cfg(test)]
mod tests;
