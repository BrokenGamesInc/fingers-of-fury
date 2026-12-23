use super::{Game, Scene};
use crate::data::lesson_count;
use crate::{Cue, Intro, Key, Mode, Quiz, Report};

impl Game {
    pub(super) fn typed(&mut self, key: Key) -> Option<Cue> {
        match (&mut self.scene, key) {
            (Scene::Intro(intro), _) => intro.press(key),
            (Scene::Quiz(quiz), Key::Letter(letter)) => Some(quiz.press(letter)),
            (Scene::Fight(fight), Key::Letter(letter)) => fight.press(letter),
            (Scene::Fight(fight), Key::Space) => fight.unleash(),
            _ => self.navigate(key),
        }
    }

    fn navigate(&mut self, key: Key) -> Option<Cue> {
        match (&self.scene, key) {
            (Scene::Menu, _) => self.pick(key),
            (Scene::Report(_), Key::Space) => self.leave_report(),
            _ => {}
        }
        None
    }

    fn pick(&mut self, key: Key) {
        match key {
            Key::Move(by) => self.choose(by),
            Key::Space => self.open_fight(Mode::Real),
            Key::Tab => self.scene = Scene::Intro(Intro::new(self.lesson)),
            _ => {}
        }
    }

    fn choose(&mut self, by: isize) {
        self.lesson = self.lesson.saturating_add_signed(by).min(self.unlocked - 1);
    }

    pub(super) fn advance(&mut self) -> bool {
        match &self.scene {
            Scene::Intro(intro) if intro.done() => self.open_quiz(),
            Scene::Quiz(quiz) if quiz.done() => self.scene = Scene::Report(Report::of_quiz(quiz)),
            Scene::Fight(fight) if fight.over() => self.finish(Report::of_fight(fight)),
            _ => return false,
        }
        true
    }

    fn open_quiz(&mut self) {
        let seed = self.seed();
        self.scene = Scene::Quiz(Quiz::new(self.lesson, seed));
    }

    pub(super) fn earn(&mut self) {
        let Scene::Fight(fight) = &self.scene else { return };
        if fight.mode == Mode::Real && fight.stage > 0 {
            let open = (fight.keys_lesson() + 1).min(lesson_count());
            self.unlocked = self.unlocked.max(open);
        }
    }

    fn finish(&mut self, report: Report) {
        self.scene = Scene::Report(report);
    }

    fn leave_report(&mut self) {
        let Scene::Report(report) = &self.scene else { return };
        match (report.mode, report.passed) {
            (None, false) => self.scene = Scene::Intro(Intro::new(self.lesson)),
            (None, true) | (Some(Mode::Spar), false) => self.open_fight(Mode::Spar),
            (Some(Mode::Spar), true) => self.open_fight(Mode::Real),
            (Some(Mode::Real), passed) => self.back_to_menu(passed.then_some(report.level)),
        }
    }

    fn back_to_menu(&mut self, reached: Option<usize>) {
        if let Some(level) = reached {
            self.lesson = level.min(self.unlocked) - 1;
        }
        self.scene = Scene::Menu;
    }
}
