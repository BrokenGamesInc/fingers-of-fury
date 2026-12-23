mod flow;

use crate::data::lesson_count;
use crate::rng::Rng;
use crate::{Cue, Fight, Intro, Key, Mode, Quiz, Report};

const LONGEST_TICK_MS: u32 = 50;

#[doc = "The screen the game is on."]
#[derive(Debug, Clone)]
pub enum Scene {
    #[doc = "Picking a lesson."]
    Menu,
    #[doc = "Explaining keys and fingers."]
    Intro(Intro),
    #[doc = "Testing the keys."]
    Quiz(Quiz),
    #[doc = "Sparring or fighting."]
    Fight(Box<Fight>),
    #[doc = "How the last phase went."]
    Report(Report),
}

#[doc = "The whole game."]
#[derive(Debug, Clone)]
pub struct Game {
    scene: Scene,
    unlocked: usize,
    lesson: usize,
    rng: Rng,
}

impl Game {
    #[doc = "A game on its menu, with some lessons unlocked and foes drawn from a seed."]
    #[must_use]
    pub fn new(seed: u64, unlocked: usize) -> Self {
        let unlocked = unlocked.clamp(1, lesson_count());
        Self { scene: Scene::Menu, unlocked, lesson: unlocked - 1, rng: Rng::new(seed) }
    }

    #[doc = "The screen the game is on."]
    #[must_use]
    pub const fn scene(&self) -> &Scene {
        &self.scene
    }

    #[doc = "How many lessons are open."]
    #[must_use]
    pub const fn unlocked(&self) -> usize {
        self.unlocked
    }

    #[doc = "The lesson picked on the menu."]
    #[must_use]
    pub const fn lesson(&self) -> usize {
        self.lesson
    }

    #[doc = "Takes one key going down. The front end drops key repeats."]
    pub fn press(&mut self, key: Key) -> Option<Cue> {
        if key == Key::Escape {
            self.scene = Scene::Menu;
            return None;
        }
        let cue = self.typed(key);
        self.earn();
        self.advance();
        cue
    }

    #[doc = "Takes one key coming up."]
    pub fn release(&mut self, key: Key) {
        if let (Scene::Intro(intro), Key::Letter(letter)) = (&mut self.scene, key) {
            intro.release(letter);
        }
    }

    #[doc = "Moves time on by some milliseconds, never by more than one long frame."]
    pub fn tick(&mut self, ms: u32) -> Option<Cue> {
        let Scene::Fight(fight) = &mut self.scene else { return None };
        let cue = fight.tick(ms.min(LONGEST_TICK_MS));
        self.earn();
        if self.advance() { Some(Cue::Clear) } else { cue }
    }

    fn seed(&mut self) -> u64 {
        let high = u64::try_from(self.rng.below(1 << 30)).unwrap_or(1);
        let low = u64::try_from(self.rng.below(1 << 30)).unwrap_or(1);
        high << 30 | low
    }

    fn open_fight(&mut self, mode: Mode) {
        let seed = self.seed();
        self.scene = Scene::Fight(Box::new(Fight::new(self.lesson, mode, seed)));
    }
}
