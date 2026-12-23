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

    #[doc = "The key most often missed."]
    #[must_use]
    pub fn weakest(&self) -> Option<u8> {
        let count = |key: &u8| self.misses.iter().map(|held| u32::from(held == key)).sum::<u32>();
        self.misses.iter().copied().max_by_key(count)
    }
}
