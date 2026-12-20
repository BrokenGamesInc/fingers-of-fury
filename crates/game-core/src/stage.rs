#[doc = "Where the player stands in the loop one step of the lesson runs."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stage {
    #[doc = "The step's key is shown and has not been tapped."]
    #[default]
    Teach,
    #[doc = "The step's key has been tapped once."]
    Validate,
    #[doc = "The step's key is tapped again to confirm it sticks."]
    Check,
    #[doc = "The step's key is drilled until the step's tap count is met."]
    Verify,
    #[doc = "The round is played with the keys learned so far."]
    Game,
    #[doc = "The step is scored and waits for a tap to close it."]
    Score,
    #[doc = "The lesson is finished."]
    Done,
}

impl Stage {
    #[doc = "The stage that follows inside the step, or None once the step is closed."]
    #[must_use]
    pub const fn within(self) -> Option<Self> {
        match self {
            Self::Teach => Some(Self::Validate),
            Self::Validate => Some(Self::Check),
            Self::Check => Some(Self::Verify),
            Self::Verify => Some(Self::Game),
            Self::Game => Some(Self::Score),
            _ => None,
        }
    }

    #[doc = "True while the player still has a step to work through."]
    #[must_use]
    pub const fn open(self) -> bool {
        !matches!(self, Self::Done)
    }

    #[doc = "True while the step is being learned rather than played."]
    #[must_use]
    pub const fn learning(self) -> bool {
        matches!(self, Self::Teach | Self::Validate | Self::Check | Self::Verify)
    }

    #[doc = "True while the step is being drilled."]
    #[must_use]
    pub const fn drilling(self) -> bool {
        matches!(self, Self::Verify)
    }

    #[doc = "True while the round is being played."]
    #[must_use]
    pub const fn playing(self) -> bool {
        matches!(self, Self::Game)
    }

    #[doc = "The next stage after a correct tap, or the stage itself when the step is over."]
    #[must_use]
    pub const fn onward(self) -> Self {
        match self {
            Self::Teach => Self::Validate,
            Self::Validate => Self::Check,
            Self::Check => Self::Verify,
            Self::Verify | Self::Game | Self::Score | Self::Done => self,
        }
    }
}
