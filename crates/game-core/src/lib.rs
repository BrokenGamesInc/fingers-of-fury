#![doc = "Pure game logic: player state, lesson progression and teaching sequences. No I/O, no side effects."]
#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Player;

impl Player {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    #[must_use]
    pub const fn first_lesson(&self) -> Lesson {
        Lesson::HomeKeys
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Lesson {
    HomeKeys,
}

#[cfg(test)]
mod tests;
