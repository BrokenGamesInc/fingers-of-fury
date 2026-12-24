mod flow;
mod lessons;
mod notes;
mod pages;
mod pause;
mod runs;

use crate::data::lesson_count;
use crate::rng::Rng;
use crate::{
    Arcade, Cabinet, Coach, Cue, Drill, Fight, Foe, Habits, Intro, Item, Key, Past, Practice, Quiz,
    Record, Report,
};
use notes::Beat;
use runs::Climb;

const LONGEST_TICK_MS: u32 = 50;

#[doc = "The screen the game is on."]
#[derive(Debug, Clone)]
pub enum Scene {
    #[doc = "The main menu, with the line picked."]
    Title(Item),
    #[doc = "Asking whether to start as a new player, and whether yes is picked."]
    Renew(bool),
    #[doc = "Who made it."]
    Credits,
    #[doc = "Picking a game and a level."]
    Menu,
    #[doc = "What the player finds hard, and the practice for it."]
    Coach(Coach),
    #[doc = "A typing exercise made for this player."]
    Drill(Box<Drill>),
    #[doc = "Explaining keys and fingers."]
    Intro(Intro),
    #[doc = "Testing the keys."]
    Quiz(Quiz),
    #[doc = "Sparring or fighting."]
    Fight(Box<Fight>),
    #[doc = "Playing one of the mini games."]
    Arcade(Box<Arcade>),
    #[doc = "How the last phase went."]
    Report(Box<Report>),
}

#[doc = "What the game remembers about right now and never saves."]
#[derive(Debug, Clone, Copy, Default)]
struct Moment {
    today: u32,
    guided: bool,
    warming: bool,
    paused: bool,
}

#[doc = "The whole game."]
#[derive(Debug, Clone)]
pub struct Game {
    scene: Scene,
    lesson: usize,
    cabinet: Cabinet,
    past: Past,
    practice: Option<Practice>,
    since: Habits,
    climb: Climb,
    beat: Beat,
    rng: Rng,
    moment: Moment,
}

impl Game {
    #[doc = "A game for a player who knows every key but has won nothing, on the page of games and levels with a level picked, counted from 1."]
    #[must_use]
    pub fn new(seed: u64, level: usize) -> Self {
        let mut game =
            Self::returning(seed, Past { learned: vec![1; lesson_count()], ..Past::default() });
        game.lesson = level.clamp(1, lesson_count()) - 1;
        game.scene = Scene::Menu;
        game
    }

    #[doc = "A game on its main menu for a player with a past."]
    #[must_use]
    pub fn returning(seed: u64, past: Past) -> Self {
        let (scene, rng, cabinet) = (Scene::Title(Item::Go), Rng::new(seed), past.cabinet());
        let (lesson, practice, since) = (past.suggested(cabinet), None, Habits::default());
        let (climb, beat) = (Climb::default(), Beat::default());
        let moment = Moment::default();
        Self { scene, lesson, cabinet, past, practice, since, climb, beat, rng, moment }
    }

    #[doc = "The screen the game is on."]
    #[must_use]
    pub const fn scene(&self) -> &Scene {
        &self.scene
    }

    #[doc = "Stars, habits and the game played last."]
    #[must_use]
    pub const fn past(&self) -> &Past {
        &self.past
    }

    #[doc = "The practice being done, if one is. Its scores and levels do not count."]
    #[must_use]
    pub const fn practice(&self) -> Option<&Practice> {
        self.practice.as_ref()
    }

    #[doc = "The lesson picked on the menu."]
    #[must_use]
    pub const fn lesson(&self) -> usize {
        self.lesson
    }

    #[doc = "The game picked on the menu."]
    #[must_use]
    pub const fn cabinet(&self) -> Cabinet {
        self.cabinet
    }

    #[doc = "The key to press now, or none while there is nothing to type."]
    #[must_use]
    pub fn wanted(&self) -> Option<u8> {
        match &self.scene {
            Scene::Intro(intro) => intro.key(),
            Scene::Quiz(quiz) => Some(quiz.wanted),
            Scene::Drill(drill) => drill.wanted(),
            Scene::Fight(fight) => fight.nearest().and_then(Foe::wants),
            Scene::Arcade(arcade) => arcade.wanted(),
            _ => None,
        }
    }

    #[doc = "The record of the run being played, if one is."]
    #[must_use]
    pub fn record(&self) -> Option<&Record> {
        match &self.scene {
            Scene::Fight(fight) => Some(&fight.record),
            Scene::Arcade(arcade) => Some(&arcade.run.record),
            _ => None,
        }
    }

    #[doc = "Takes one key going down. The front end drops key repeats."]
    pub fn press(&mut self, key: Key) -> Option<Cue> {
        match key {
            Key::Escape => self.step_out(),
            Key::Space if self.moment.paused => self.moment.paused = false,
            _ if self.moment.paused => {}
            _ => return self.take(key),
        }
        None
    }

    fn take(&mut self, key: Key) -> Option<Cue> {
        let before = self.sight();
        let cue = self.typed(key);
        self.note(key, before);
        self.settle();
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
        if self.moment.paused {
            return None;
        }
        let ms = ms.min(LONGEST_TICK_MS);
        self.beat.wait(ms);
        let cue = self.pass(ms);
        self.settle();
        cue
    }

    fn pass(&mut self, ms: u32) -> Option<Cue> {
        match &mut self.scene {
            Scene::Fight(fight) => fight.tick(ms),
            Scene::Arcade(arcade) => arcade.tick(ms),
            Scene::Report(report) => report.wait(ms),
            Scene::Drill(drill) => drill.tally.wait(ms),
            Scene::Quiz(quiz) => quiz.tally.wait(ms),
            _ => None,
        }
    }
}
