#[doc = "How a player did over a run of taps."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Run {
    #[doc = "Correct taps."]
    pub correct: u32,
    #[doc = "Taps on the wrong key."]
    pub missed: u32,
    #[doc = "The current unbroken run of correct taps."]
    pub streak: u32,
    #[doc = "The longest unbroken run of correct taps."]
    pub best_streak: u32,
}

impl Run {
    #[doc = "A run with nothing recorded."]
    #[must_use]
    pub const fn new() -> Self {
        Self { correct: 0, missed: 0, streak: 0, best_streak: 0 }
    }

    #[doc = "One point per correct tap, whatever the misses."]
    #[must_use]
    pub const fn score(&self) -> u32 {
        self.correct
    }

    #[doc = "Correct taps as a percentage of all taps, or zero when nothing was tapped."]
    #[must_use]
    pub const fn accuracy(&self) -> u32 {
        let total = self.correct + self.missed;
        if total == 0 {
            return 0;
        }
        self.correct * 100 / total
    }

    #[doc = "The longest unbroken run of correct taps in this run."]
    #[must_use]
    pub const fn best_streak(&self) -> u32 {
        self.best_streak
    }

    #[doc = "Correct taps per minute over `seconds` of play, or zero when no time passed."]
    #[must_use]
    pub const fn rate(&self, seconds: u32) -> u32 {
        if seconds == 0 {
            return 0;
        }
        self.correct * 60 / seconds
    }

    #[doc = "Records one correct tap."]
    #[must_use]
    pub const fn hit(self) -> Self {
        let streak = self.streak + 1;
        let best = if streak > self.best_streak { streak } else { self.best_streak };
        Self { correct: self.correct + 1, streak, best_streak: best, ..self }
    }

    #[doc = "Records one tap on the wrong key, which breaks the streak."]
    #[must_use]
    pub const fn miss(self) -> Self {
        Self { missed: self.missed + 1, streak: 0, ..self }
    }
}
