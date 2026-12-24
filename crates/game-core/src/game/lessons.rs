use super::{Game, Scene};
use crate::data::new_keys;
use crate::{Intro, Mode, Quiz};

impl Game {
    #[doc = "Goes on with the lessons: learn the keys, practise them, then play their level. After all of them it opens a run."]
    pub(super) fn go(&mut self) {
        self.lesson = self.past.suggested(self.cabinet);
        match self.past.unfinished(0) {
            Some(lesson) if self.past.knows(lesson) => self.open_lesson_run(Mode::Spar),
            Some(_) => self.teach(),
            None => self.open_run(),
        }
    }

    pub(super) fn teach(&mut self) {
        self.explain(new_keys(self.lesson));
    }

    fn explain(&mut self, keys: &[u8]) {
        self.scene = Scene::Intro(Intro::new(self.lesson, keys));
    }

    pub(super) fn open_quiz(&mut self) {
        let seed = self.seed();
        self.scene = Scene::Quiz(Quiz::new(self.lesson, seed));
    }

    #[doc = "Remembers a test that was passed."]
    pub(super) fn graduate(&mut self) {
        if matches!(&self.scene, Scene::Quiz(quiz) if quiz.passed()) {
            self.past.learn(self.lesson);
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
