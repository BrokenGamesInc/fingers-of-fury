use crate::data::{lesson_count, new_keys};
use crate::{Cabinet, Habits};

const LEVELS_SAVED: usize = 32;
#[doc = "The most stars one level of one game can earn."]
pub const STARS: u32 = 3;

#[doc = "What the game knows of a player: stars won, habits, and the game played last."]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Past {
    #[doc = "Stars of every level of every game, in save slots."]
    pub stars: Vec<u32>,
    #[doc = "A one for each lesson whose test was passed, whatever was won in the games."]
    pub learned: Vec<u32>,
    #[doc = "What the player finds hard."]
    pub habits: Habits,
    #[doc = "The number of the game played last."]
    pub seat: u32,
    #[doc = "The day of the last lesson learned or warm-up done, counted from 1970."]
    pub warmed: u32,
}

#[doc = "The stars a beaten level earns for its right presses in a hundred."]
pub(crate) const fn stars_for(accuracy: u32) -> u32 {
    match accuracy {
        97.. => STARS,
        93.. => 2,
        _ => 1,
    }
}

impl Past {
    #[doc = "Stars won on one level of one game: none until its boss is beaten."]
    #[must_use]
    pub fn stars_of(&self, cabinet: Cabinet, level: usize) -> u32 {
        self.stars.get(cabinet.slot(level)).copied().unwrap_or(0).min(STARS)
    }

    pub(crate) fn award(&mut self, slot: usize, stars: u32) {
        self.stars.resize(self.stars.len().max(slot + 1), 0);
        if let Some(held) = self.stars.get_mut(slot) {
            *held = stars.max(*held);
        }
    }

    #[doc = "True once the boss of a level is beaten in any game."]
    #[must_use]
    pub fn beaten(&self, level: usize) -> bool {
        Cabinet::ALL.iter().any(|cabinet| self.stars_of(*cabinet, level) > 0)
    }

    #[doc = "True once the test of a lesson is passed."]
    #[must_use]
    pub fn knows(&self, lesson: usize) -> bool {
        self.learned.get(lesson).is_some_and(|held| *held > 0)
    }

    pub(crate) fn learn(&mut self, lesson: usize) {
        self.learned.resize(self.learned.len().max(lesson + 1), 0);
        if let Some(held) = self.learned.get_mut(lesson) {
            *held = 1;
        }
    }

    #[doc = "The first lesson from one on whose test or whose boss is still to pass."]
    pub(crate) fn unfinished(&self, from: usize) -> Option<usize> {
        (from..lesson_count()).find(|lesson| !self.knows(*lesson) || !self.beaten(*lesson))
    }

    #[doc = "The first lesson from one on whose keys are not learned yet."]
    pub(crate) fn unlearned(&self, from: usize) -> Option<usize> {
        (from..lesson_count()).find(|lesson| !self.knows(*lesson))
    }

    #[doc = "How many lessons are still to learn, whatever was won in the games."]
    #[must_use]
    pub fn to_learn(&self) -> usize {
        (0..lesson_count()).filter(|lesson| !self.knows(*lesson)).count()
    }

    #[doc = "Every key of the lessons learned so far."]
    pub(crate) fn known(&self) -> Vec<u8> {
        let lessons = (0..lesson_count()).filter(|lesson| self.knows(*lesson));
        lessons.flat_map(|lesson| new_keys(lesson).iter().copied()).collect()
    }

    #[doc = "Stars won in all, and stars there are to win."]
    #[must_use]
    pub fn total(&self) -> (u32, u32) {
        let levels =
            || (0..lesson_count()).flat_map(|level| Cabinet::ALL.map(|game| (game, level)));
        let won = levels().map(|(game, level)| self.stars_of(game, level)).sum();
        (won, levels().map(|_| STARS).sum())
    }

    #[doc = "The level to play next in a game: the first whose test or whose boss is still to pass, or after all of them the one with the fewest stars."]
    #[must_use]
    pub fn suggested(&self, cabinet: Cabinet) -> usize {
        let stars = |level: &usize| self.stars_of(cabinet, *level);
        let fewest = || (0..lesson_count()).min_by_key(stars).unwrap_or(0);
        self.unfinished(0).unwrap_or_else(fewest)
    }

    pub(crate) fn cabinet(&self) -> Cabinet {
        let seat = usize::try_from(self.seat).unwrap_or(0);
        Cabinet::ALL.get(seat).copied().unwrap_or(Cabinet::Fight)
    }
}

impl Cabinet {
    #[doc = "Where the save keeps a level of this game."]
    #[must_use]
    pub fn slot(self, lesson: usize) -> usize {
        self.number() * LEVELS_SAVED + lesson
    }
}
