use crate::data::{keys_of, new_keys};
use crate::rng::Rng;
use crate::{Cue, Tally};

const PROMPTS: u32 = 14;
const TRIES: u32 = 3;
const PASS: u32 = 80;

#[doc = "The test of a lesson: find each asked key with no key lit."]
#[derive(Debug, Clone)]
pub struct Quiz {
    #[doc = "The lesson being tested."]
    pub lesson: usize,
    #[doc = "The key asked for."]
    pub wanted: u8,
    #[doc = "Prompts answered."]
    pub asked: u32,
    #[doc = "Wrong presses on this prompt; above zero the finger is shown."]
    pub slips: u32,
    #[doc = "Prompts answered right at the first press."]
    pub first_try: u32,
    #[doc = "Presses so far."]
    pub tally: Tally,
    again: Option<u8>,
    rng: Rng,
}

impl Quiz {
    pub(crate) fn new(lesson: usize, seed: u64) -> Self {
        let rng = Rng::new(seed);
        let tally = Tally::default();
        let wanted = new_keys(lesson).first().copied().unwrap_or(b'F');
        Self { lesson, wanted, asked: 0, slips: 0, first_try: 0, tally, again: None, rng }
    }

    #[doc = "How many prompts the test asks."]
    #[must_use]
    pub const fn prompts() -> u32 {
        PROMPTS
    }

    pub(crate) const fn done(&self) -> bool {
        self.asked >= PROMPTS
    }

    pub(crate) const fn passed(&self) -> bool {
        self.first_try * 100 >= PROMPTS * PASS
    }

    pub(crate) fn press(&mut self, key: u8) -> Cue {
        if key != self.wanted {
            return self.slip();
        }
        self.tally.hit();
        self.first_try += u32::from(self.slips == 0);
        self.next();
        Cue::Good
    }

    fn slip(&mut self) -> Cue {
        self.tally.miss(Some(self.wanted));
        self.slips += 1;
        self.again = Some(self.wanted);
        if self.slips >= TRIES {
            self.next();
        }
        Cue::Wrong
    }

    fn next(&mut self) {
        self.asked += 1;
        self.slips = 0;
        let back = self.asked.is_multiple_of(3);
        let missed = self.again.take_if(|_| back);
        self.wanted = missed.unwrap_or_else(|| self.draw());
    }

    fn draw(&mut self) -> u8 {
        let from = if self.asked.is_multiple_of(2) {
            new_keys(self.lesson).to_vec()
        } else {
            keys_of(self.lesson)
        };
        self.rng.pick(&from)
    }
}
