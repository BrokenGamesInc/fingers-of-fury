#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod file;

use game_core::{LessonId, lesson_name, lesson_of};

pub use crate::file::{path, read, write};

#[doc = "How far a player has got: the lesson to continue on, the best score, and whether a file held them."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progress {
    #[doc = "True while a save file was read from the disk."]
    pub found: bool,
    #[doc = "The lesson the player continues on."]
    pub lesson: LessonId,
    #[doc = "The best score the player reached."]
    pub score: u32,
}

impl Progress {
    #[doc = "The best score a save has reached, kept when a later one is lower."]
    #[must_use]
    pub const fn better(self, score: u32) -> u32 {
        if self.score < score { score } else { self.score }
    }

    #[doc = "The save after a lesson was passed: it continues on the lesson that follows, never on an earlier one, and keeps the best score."]
    #[must_use]
    pub fn kept(self, passed: LessonId, score: u32) -> Self {
        let onward = passed.next().unwrap_or(passed);
        Self { found: true, lesson: self.lesson.max(onward), score: self.better(score) }
    }
}

#[doc = "The progress a saved text holds, or a fresh one when the text is not a save."]
#[must_use]
pub fn decode(text: &str) -> Progress {
    let mut parts = text.split_whitespace();
    let lesson = lesson_of(parts.next().unwrap_or(""));
    let score = parts.next().unwrap_or("0").parse().unwrap_or(0);
    Progress { found: true, lesson, score }
}

#[doc = "The text a progress saves as: its lesson and its score, one line."]
#[must_use]
pub fn encode(progress: Progress) -> String {
    format!("{} {}", lesson_name(progress.lesson), progress.score)
}

#[cfg(test)]
mod tests;
