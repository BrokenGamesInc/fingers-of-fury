#![doc = "What the last tap did, read from how the run of taps changed."]

use game_core::Run;

#[doc = "What the last tap did."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Tap {
    #[doc = "No tap yet, or one that changed nothing."]
    #[default]
    Quiet,
    #[doc = "The tap was right."]
    Hit,
    #[doc = "The tap was wrong."]
    Miss,
}

#[doc = "What a tap did, from the run before it and the run after it."]
#[must_use]
pub(crate) const fn tap_of(before: Run, after: Run) -> Tap {
    if after.missed > before.missed {
        Tap::Miss
    } else if after.correct > before.correct {
        Tap::Hit
    } else {
        Tap::Quiet
    }
}
