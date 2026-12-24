use crate::ring::turned;
use crate::{Cabinet, Finding, Habits, Key};

#[doc = "The training page: what a player finds hard and the practice for it."]
#[derive(Debug, Clone)]
pub struct Coach {
    #[doc = "What is hard, the worst first."]
    pub findings: Vec<Finding>,
    #[doc = "The one picked."]
    pub at: usize,
    #[doc = "The game that follows the exercise."]
    pub cabinet: Cabinet,
}

impl Coach {
    pub(crate) fn new(habits: &Habits) -> Self {
        let mut coach = Self { findings: habits.findings(), at: 0, cabinet: Cabinet::Raid };
        coach.pick(0);
        coach
    }

    #[doc = "The trouble picked, or none when nothing stands out."]
    #[must_use]
    pub fn picked(&self) -> Option<Finding> {
        self.findings.get(self.at).copied()
    }

    fn pick(&mut self, at: usize) {
        self.at = at;
        self.cabinet = self.picked().map_or(self.cabinet, |held| held.trouble.cabinet());
    }

    #[doc = "Takes a key that moves about the page and says whether it was one. Keys with no use here count as such."]
    pub(crate) fn press(&mut self, key: Key) -> bool {
        match key {
            Key::Move(by) => self.pick(turned(self.at, by, self.findings.len())),
            Key::Letter(b'F') => self.cabinet = self.cabinet.turned(-1),
            Key::Letter(b'J') => self.cabinet = self.cabinet.turned(1),
            _ => {}
        }
        !matches!(key, Key::Space | Key::Tab)
    }
}
