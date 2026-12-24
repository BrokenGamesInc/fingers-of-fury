use crate::Habits;
use crate::data::new_keys;

const MET: u32 = 5;
const SHAKY: u32 = 50;
const HARD: u32 = 120;

#[doc = "How well a player knows a key now."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    #[doc = "Hardly typed yet."]
    Unmet,
    #[doc = "It rarely slips."]
    Good,
    #[doc = "It slips now and then."]
    Shaky,
    #[doc = "It slips often."]
    Hard,
}

impl Habits {
    #[doc = "How well a key is known."]
    #[must_use]
    pub fn health(&self, key: u8) -> Health {
        let trace = self.key(key);
        match trace.slips() {
            _ if trace.tries() < MET => Health::Unmet,
            HARD.. => Health::Hard,
            SHAKY.. => Health::Shaky,
            _ => Health::Good,
        }
    }

    #[doc = "True when a new key of a lesson slips often."]
    #[must_use]
    pub fn needs(&self, lesson: usize) -> bool {
        new_keys(lesson).iter().any(|key| self.health(*key) == Health::Hard)
    }

    #[doc = "True when a new key of a lesson has hardly been typed."]
    #[must_use]
    pub fn meets(&self, lesson: usize) -> bool {
        new_keys(lesson).iter().any(|key| self.health(*key) == Health::Unmet)
    }
}
