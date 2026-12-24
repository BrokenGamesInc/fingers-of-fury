use crate::ring::{next, place};

#[doc = "What the main menu offers."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    #[doc = "The next level, straight away."]
    Go,
    #[doc = "From the first lesson again, as a new player."]
    New,
    #[doc = "Every game and every level."]
    Levels,
    #[doc = "Practice made for this player."]
    Training,
    #[doc = "Sentences to type from the keys learned so far."]
    Scrolls,
    #[doc = "Sound on or off. The front end does it."]
    Sound,
    #[doc = "The whole screen or a window. The front end does it."]
    Screen,
    #[doc = "Who made it."]
    Credits,
    #[doc = "Closes the game. The front end does it."]
    Exit,
}

impl Item {
    #[doc = "Every line of the main menu, from the top."]
    pub const ALL: [Self; 9] = [
        Self::Go,
        Self::New,
        Self::Levels,
        Self::Training,
        Self::Scrolls,
        Self::Sound,
        Self::Screen,
        Self::Credits,
        Self::Exit,
    ];

    #[doc = "Its place on the menu, from 0."]
    #[must_use]
    pub fn number(self) -> usize {
        place(&Self::ALL, &self)
    }

    pub(crate) fn stepped(self, by: isize) -> Self {
        next(&Self::ALL, self, by)
    }
}
