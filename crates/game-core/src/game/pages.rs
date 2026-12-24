use super::{Game, Scene};
use crate::{Coach, Cue, Item, Key, Past, Practice, Task};

impl Game {
    #[doc = "The line of the main menu a key would choose."]
    #[must_use]
    pub fn chosen(&self, key: Key) -> Option<Item> {
        match self.scene {
            Scene::Title(item) if key == Key::Space => Some(item),
            _ => None,
        }
    }

    #[doc = "True for a player who has never typed here: the game starts with a lesson."]
    #[must_use]
    pub fn fresh(&self) -> bool {
        self.past.habits.ever() == 0 && self.past.total().0 == 0
    }

    pub(super) fn title(&mut self, item: Item, key: Key) -> Option<Cue> {
        match key {
            Key::Move(by) => self.scene = Scene::Title(item.stepped(by)),
            Key::Letter(b'F') => self.scene = Scene::Title(item.stepped(-1)),
            Key::Letter(b'J') => self.scene = Scene::Title(item.stepped(1)),
            Key::Space => self.open(item),
            _ => return None,
        }
        Some(Cue::Bounce)
    }

    fn open(&mut self, item: Item) {
        match item {
            Item::Go => self.go(),
            Item::New => self.ask(),
            Item::Training => self.open_coach(),
            Item::Scrolls => self.open_scroll(),
            _ => self.show(item),
        }
    }

    fn show(&mut self, item: Item) {
        match item {
            Item::Levels => self.scene = Scene::Menu,
            Item::Credits => self.scene = Scene::Credits,
            _ => {}
        }
    }

    fn ask(&mut self) {
        if self.fresh() {
            self.go();
        } else {
            self.scene = Scene::Renew(false);
        }
    }

    #[doc = "True when a key is about to start a new player, so that the old save can be put away first."]
    #[must_use]
    pub const fn renews(&self, key: Key) -> bool {
        matches!((&self.scene, key), (Scene::Renew(true), Key::Space))
    }

    pub(super) fn renew(&mut self, sure: bool, key: Key) -> Option<Cue> {
        match key {
            Key::Move(_) | Key::Letter(b'F' | b'J') => self.scene = Scene::Renew(!sure),
            Key::Space if sure => self.start_over(),
            Key::Space => self.leave(),
            _ => return None,
        }
        Some(Cue::Bounce)
    }

    fn start_over(&mut self) {
        self.past = Past::default();
        self.cabinet = self.past.cabinet();
        self.go();
    }

    pub(super) fn open_coach(&mut self) {
        self.practice = None;
        self.scene = Scene::Coach(Coach::new(&self.past.habits));
    }

    pub(super) fn coach(&mut self, key: Key) -> Option<Cue> {
        let Scene::Coach(coach) = &mut self.scene else { return None };
        if !coach.press(key) {
            self.practise(key);
        }
        Some(Cue::Bounce)
    }

    #[doc = "Space starts with the exercise, tab goes straight to the game. With nothing to train, the next level opens."]
    fn practise(&mut self, key: Key) {
        let Scene::Coach(coach) = &self.scene else { return };
        let Some(finding) = coach.picked() else { return self.go() };
        let practice = Practice::new(finding.trouble, coach.cabinet, &self.past.habits);
        match key {
            Key::Tab => self.open_practice(practice),
            _ => self.open_drill(practice),
        }
    }

    #[doc = "One step back: a practice to the training page, a run to the levels, a page to the main menu."]
    pub(super) fn leave(&mut self) {
        match self.line() {
            _ if self.reading() => self.scene = Scene::Title(Item::Scrolls),
            Some(item) => self.scene = Scene::Title(item),
            None if self.practice.is_some() => self.open_coach(),
            None => self.scene = Scene::Menu,
        }
    }

    fn reading(&self) -> bool {
        match &self.scene {
            Scene::Drill(drill) => drill.scroll,
            Scene::Report(report) => report.task == Task::Scroll,
            _ => false,
        }
    }

    #[doc = "The line of the main menu that a page was opened from."]
    const fn line(&self) -> Option<Item> {
        match &self.scene {
            Scene::Title(item) => Some(*item),
            Scene::Menu => Some(Item::Levels),
            Scene::Credits => Some(Item::Credits),
            Scene::Renew(_) => Some(Item::New),
            Scene::Coach(_) => Some(Item::Training),
            _ => None,
        }
    }
}
