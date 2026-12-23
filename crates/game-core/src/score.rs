use crate::data::number;

#[doc = "Stars caught and mistakes made."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Score {
    #[doc = "Stars caught."]
    pub catches: u16,
    #[doc = "Wrong presses and stars dropped."]
    pub mistakes: u16,
}

impl Score {
    #[doc = "Catches as a percentage of all stars."]
    #[must_use]
    pub fn percent(self) -> u32 {
        let catches = u32::from(self.catches);
        let all = catches + u32::from(self.mistakes);
        (catches * 100).checked_div(all).unwrap_or(0)
    }

    #[doc = "True when the percentage reaches the pass mark of the lesson."]
    #[must_use]
    pub fn passed(self) -> bool {
        self.percent() >= number("pass_percent")
    }
}
