use super::{Game, Scene};
use crate::data::new_keys;
use crate::{Intro, Item, Mode, Quiz, Task};

impl Game {
    #[doc = "Goes on with the lessons: learn the keys, practise them, then play their level. After all of them it opens a run."]
    pub(super) fn go(&mut self) {
        self.lesson = self.past.suggested(self.cabinet);
        match self.past.unfinished(0) {
            _ if self.cold() => self.warm_up(),
            Some(lesson) if self.past.knows(lesson) => self.open_lesson_run(Mode::Spar),
            Some(_) => self.teach(),
            None => self.open_run(),
        }
    }

    #[doc = "True on a new day for a player with old keys to look back at."]
    fn cold(&self) -> bool {
        self.past.warmed < self.moment.today && self.past.knows(0) && self.past.knows(1)
    }

    fn warm_up(&mut self) {
        let seed = self.seed();
        self.scene = Scene::Quiz(Quiz::over(self.past.known(), self.lesson, seed));
    }

    #[doc = "After the keys are explained comes their test, or after a warm-up the next lesson."]
    pub(super) fn explained(&mut self) {
        if std::mem::take(&mut self.moment.warming) { self.go() } else { self.open_quiz() }
    }

    pub(super) fn teach(&mut self) {
        self.explain(new_keys(self.lesson));
    }

    fn explain(&mut self, keys: &[u8]) {
        self.moment.warming = false;
        self.scene = Scene::Intro(Intro::new(self.lesson, keys));
    }

    pub(super) fn open_quiz(&mut self) {
        let seed = self.seed();
        self.scene = Scene::Quiz(Quiz::new(self.lesson, seed));
    }

    #[doc = "Remembers a test that was passed."]
    pub(super) fn graduate(&mut self) {
        let Scene::Quiz(quiz) = &self.scene else { return };
        if quiz.review {
            self.past.warmed = self.moment.today;
        } else if quiz.passed() {
            self.past.learn(self.lesson);
            self.past.warmed = self.moment.today;
        }
    }

    #[doc = "What follows a test, a practice round or a level on the way through the lessons."]
    pub(super) fn go_on(&mut self) {
        let Scene::Report(report) = &self.scene else { return };
        match (report.mode, report.passed) {
            (None, false) => self.explain(&report.missed.clone()),
            (None, true) | (Some(Mode::Spar), false) => self.open_lesson_run(Mode::Spar),
            (Some(Mode::Spar), true) => self.open_lesson_run(Mode::Real),
            (_, passed) if report.guided => self.next_lesson(passed),
            (_, passed) => self.back_to_menu(passed.then_some(report.level)),
        }
    }

    #[doc = "What follows a warm-up or a scroll."]
    pub(super) fn after_task(&mut self) {
        let Scene::Report(report) = &self.scene else { return };
        if report.task == Task::Scroll {
            self.scene = Scene::Title(Item::Scrolls);
        } else {
            self.warmed_up(&report.missed.clone());
        }
    }

    #[doc = "Explains the keys a warm-up found forgotten, then goes on."]
    fn warmed_up(&mut self, forgotten: &[u8]) {
        if forgotten.is_empty() {
            return self.go();
        }
        self.explain(forgotten);
        self.moment.warming = true;
    }

    #[doc = "The lesson after a level that was beaten, or the same level again."]
    fn next_lesson(&mut self, passed: bool) {
        match self.past.unfinished(self.lesson + 1) {
            _ if !passed => self.open_lesson_run(Mode::Real),
            Some(lesson) => {
                self.lesson = lesson;
                self.teach();
            }
            None => self.scene = Scene::Menu,
        }
    }
}
