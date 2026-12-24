use super::{Game, Scene};
use crate::data::lesson_count;
use crate::{Cue, Key, Mode, Report, Task};

impl Game {
    pub(super) fn typed(&mut self, key: Key) -> Option<Cue> {
        match (&mut self.scene, key) {
            (Scene::Intro(intro), _) => intro.press(key),
            (Scene::Quiz(quiz), Key::Letter(letter)) => Some(quiz.press(letter)),
            (Scene::Drill(drill), _) => key.typed().map(|key| drill.press(key)),
            (Scene::Arcade(arcade), _) => arcade.press(key),
            (Scene::Fight(fight), _) => fight.take(key),
            _ => self.navigate(key),
        }
    }

    fn navigate(&mut self, key: Key) -> Option<Cue> {
        match (&self.scene, key) {
            (Scene::Title(item), _) => return self.title(*item, key),
            (Scene::Coach(_), _) => return self.coach(key),
            (Scene::Renew(sure), _) => return self.renew(*sure, key),
            _ => self.move_on(key),
        }
        None
    }

    fn move_on(&mut self, key: Key) {
        match &self.scene {
            Scene::Menu => self.pick(key),
            Scene::Credits if key == Key::Space => self.leave(),
            Scene::Report(report) if report.closes(key) => self.leave_report(key),
            _ => {}
        }
    }

    fn pick(&mut self, key: Key) {
        match key {
            Key::Move(by) => self.choose(by),
            Key::Letter(b'F') => self.cabinet = self.cabinet.turned(-1),
            Key::Letter(b'J') => self.cabinet = self.cabinet.turned(1),
            Key::Space => self.teach(),
            Key::Tab => self.open_run(),
            _ => {}
        }
    }

    fn choose(&mut self, by: isize) {
        self.lesson = self.lesson.saturating_add_signed(by).min(lesson_count() - 1);
    }

    pub(super) fn settle(&mut self) {
        self.climb();
        match (self.ended(), &self.scene) {
            (Some(report), _) => self.finish(report),
            (_, Scene::Intro(intro)) if intro.done() => self.explained(),
            (_, Scene::Drill(drill)) if drill.owes() => self.next_line(),
            _ => {}
        }
    }

    #[doc = "The report of what has just ended."]
    fn ended(&self) -> Option<Report> {
        match &self.scene {
            Scene::Quiz(quiz) => quiz.done().then(|| Report::of_quiz(quiz)),
            Scene::Drill(drill) => drill.done().then(|| Report::of_drill(drill)),
            Scene::Fight(fight) => fight.over().then(|| Report::of_fight(fight)),
            Scene::Arcade(arcade) => arcade.run.over().then(|| Report::of_run(arcade)),
            _ => None,
        }
    }

    fn next_line(&mut self) {
        if let Scene::Drill(drill) = &mut self.scene {
            drill.write(&self.past.habits);
        }
    }

    #[doc = "Shows a report with what the player finds hardest, and what a practice changed."]
    fn finish(&mut self, report: Report) {
        self.graduate();
        let (practice, unlearned) = (self.practice.clone(), self.past.to_learn());
        let finding = self.past.habits.findings().first().copied();
        let now = practice.as_ref().and_then(|held| held.now(&self.since));
        let guided = (self.moment.guided || self.stopped(&report)) && practice.is_none();
        let level = if guided { self.lesson + 1 } else { report.level };
        let report = Report { level, guided, unlearned, finding, practice, now, ..report };
        self.scene = Scene::Report(Box::new(report));
    }

    #[doc = "True for a run that ended because the next level has keys not learned yet. The lessons go on from there."]
    fn stopped(&mut self, report: &Report) -> bool {
        let own = self.practice.is_none() && !self.moment.guided;
        let real = report.mode == Some(Mode::Real) && report.passed && !report.champion;
        let stopped = real && own && !self.past.knows(report.level - 1);
        if stopped {
            self.lesson = report.level - 2;
        }
        stopped
    }

    fn leave_report(&mut self, key: Key) {
        let Scene::Report(report) = &self.scene else { return };
        match (report.mode, report.practice.clone()) {
            (None, Some(practice)) => self.open_practice(practice),
            (Some(_), Some(_)) => self.open_coach(),
            _ if key == Key::Tab => self.open_coach(),
            _ if report.task != Task::Lesson => self.after_task(),
            _ => self.go_on(),
        }
    }

    pub(super) fn back_to_menu(&mut self, reached: Option<usize>) {
        if let Some(level) = reached {
            self.lesson = level.min(lesson_count()) - 1;
        }
        self.scene = Scene::Menu;
    }
}
