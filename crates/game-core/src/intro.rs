use crate::data::new_keys;
use crate::{Cue, Key};

const TIMES: u32 = 3;

#[doc = "The explanation of a lesson's keys: rest the hands, then meet each key."]
#[derive(Debug, Clone)]
pub struct Intro {
    #[doc = "The lesson being explained."]
    pub lesson: usize,
    #[doc = "Which key is shown, or none while the hands are being rested."]
    pub at: Option<usize>,
    #[doc = "How often the shown key was pressed."]
    pub presses: u32,
    held: [bool; 2],
    keys: Vec<u8>,
}

impl Intro {
    #[doc = "Explains some keys of a lesson, with the space bar after those of the first one."]
    pub(crate) fn new(lesson: usize, keys: &[u8]) -> Self {
        let (at, thumb) = if lesson == 0 { (None, Some(b' ')) } else { (Some(0), None) };
        let keys = keys.iter().copied().chain(thumb).collect();
        Self { lesson, at, presses: 0, held: [false; 2], keys }
    }

    #[doc = "The key being explained."]
    #[must_use]
    pub fn key(&self) -> Option<u8> {
        self.keys.get(self.at?).copied()
    }

    #[doc = "Whether the left and the right resting keys are down."]
    #[must_use]
    pub const fn held(&self) -> [bool; 2] {
        self.held
    }

    pub(crate) fn done(&self) -> bool {
        self.at.is_some_and(|at| at >= self.keys.len())
    }

    pub(crate) fn release(&mut self, key: u8) {
        self.hold(key, false);
    }

    fn hold(&mut self, key: u8, down: bool) {
        let resting = new_keys(0).iter().position(|held| *held == key);
        if let Some(held) = resting.and_then(|at| self.held.get_mut(at)) {
            *held = down;
        }
    }

    pub(crate) fn press(&mut self, key: Key) -> Option<Cue> {
        let letter = key.typed()?;
        self.hold(letter, true);
        match self.at {
            None => self.rest(),
            Some(at) => Some(self.meet(at, letter)),
        }
    }

    fn rest(&mut self) -> Option<Cue> {
        if self.held != [true, true] {
            return None;
        }
        self.at = Some(0);
        Some(Cue::Good)
    }

    fn meet(&mut self, at: usize, letter: u8) -> Cue {
        if self.key() != Some(letter) {
            return Cue::Wrong;
        }
        self.count(at);
        Cue::Good
    }

    const fn count(&mut self, at: usize) {
        self.presses += 1;
        if self.presses >= TIMES {
            self.presses = 0;
            self.at = Some(at + 1);
        }
    }
}
