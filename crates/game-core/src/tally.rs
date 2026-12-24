use crate::Cue;

#[doc = "Right and wrong key presses and how long they took."]
#[derive(Debug, Clone, Default)]
pub struct Tally {
    #[doc = "Right presses."]
    pub right: u32,
    #[doc = "Wrong presses."]
    pub wrong: u32,
    #[doc = "Unbroken right presses now."]
    pub combo: u32,
    #[doc = "The longest unbroken run."]
    pub chain: u32,
    #[doc = "Milliseconds played."]
    pub ms: u32,
    misses: Vec<u8>,
}

impl Tally {
    #[doc = "Counts the time from the first right key on."]
    pub(crate) const fn wait(&mut self, ms: u32) -> Option<Cue> {
        self.ms += if self.right > 0 { ms } else { 0 };
        None
    }

    pub(crate) fn hit(&mut self) {
        self.right += 1;
        self.combo += 1;
        self.chain = self.chain.max(self.combo);
    }

    pub(crate) fn miss(&mut self, wanted: Option<u8>) {
        self.wrong += 1;
        self.combo = 0;
        self.misses.extend(wanted);
    }

    #[doc = "Right presses as a percentage of all presses."]
    #[must_use]
    pub fn accuracy(&self) -> u32 {
        (self.right * 100).checked_div(self.right + self.wrong).unwrap_or(0)
    }

    #[doc = "Right presses per minute."]
    #[must_use]
    pub fn speed(&self) -> u32 {
        (self.right * 60_000).checked_div(self.ms).unwrap_or(0)
    }

    #[doc = "Right presses, wrong presses, and wrong ones whose meant key is clear."]
    pub(crate) const fn marks(&self) -> (u32, u32, usize) {
        (self.right, self.wrong, self.misses.len())
    }

    #[doc = "The key the last clear mistake was meant to be."]
    pub(crate) fn blamed(&self) -> Option<u8> {
        self.misses.last().copied()
    }
}
