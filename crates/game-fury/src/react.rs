use crate::view::Shown;
use game_core::{Cabinet, Cue, Mode, Scene};
use game_save::{Progress, shelve, write};
use std::path::Path;

const FLASH_MS: u32 = 200;
const SHAKE_MS: u32 = 240;

impl Shown {
    pub(crate) const fn react(&mut self, cue: Cue) {
        match cue {
            _ if self.feel.quiet.calm => {}
            Cue::Wrong => self.feel.flash = FLASH_MS,
            Cue::Fury => self.feel.shake = SHAKE_MS,
            Cue::Hurt => (self.feel.flash, self.feel.shake) = (FLASH_MS, SHAKE_MS),
            _ => {}
        }
    }

    pub(crate) fn keep(&mut self) -> bool {
        let before = self.progress.clone();
        self.record();
        before != self.progress
    }

    #[doc = "Saves at the end of a run and when a level is won, never in the middle of typing."]
    fn record(&mut self) {
        if let Some(result) = self.finished() {
            self.progress.record(result);
        }
        if matches!(self.game.scene(), Scene::Report(_)) {
            self.learned();
        } else if self.game.past().stars != self.progress.stars {
            self.bank();
        }
    }

    fn learned(&mut self) {
        let past = self.game.past();
        self.progress.stars.clone_from(&past.stars);
        self.progress.learned.clone_from(&past.learned);
        (self.progress.habits, self.progress.seat) = (past.habits.row(), past.seat);
        self.progress.warmed = past.warmed;
        self.progress.off = self.feel.quiet.row();
    }

    #[doc = "The save slot and the score of a run that has just ended. A practice run has none."]
    fn finished(&self) -> Option<(usize, u32)> {
        let Scene::Report(report) = self.game.scene() else { return None };
        let real = report.mode == Some(Mode::Real) && report.practice.is_none();
        real.then(|| (report.cabinet.slot(report.lesson), report.score))
    }

    pub(crate) fn bank(&mut self) -> bool {
        let before = self.progress.clone();
        if let Some(result) = self.standing().filter(|_| self.game.practice().is_none()) {
            self.progress.record(result);
        }
        self.learned();
        before != self.progress
    }

    #[doc = "Writes the progress down and remembers whether that failed."]
    pub(crate) fn save(&mut self, path: &Path) {
        self.unsaved = write(path, &self.progress).is_err();
        self.stayed &= self.unsaved;
    }

    #[doc = "Saves on the way out of a page when there is something new, or something an earlier save could not write."]
    pub(crate) fn store(&mut self, path: &Path) {
        if self.bank() || self.unsaved {
            self.save(path);
        }
    }

    #[doc = "Puts the save away for a new player, and says whether that worked. The old progress stays when it did not."]
    pub(crate) fn renew(&mut self, path: &Path) -> bool {
        self.store(path);
        self.unsaved = self.unsaved || shelve(path).is_err();
        let ready = !self.unsaved;
        if ready {
            self.progress = Progress { off: self.feel.quiet.row(), ..Progress::default() };
        }
        ready
    }

    #[doc = "Saves before the game closes and says whether to close. A failed save holds the game open once, to be told."]
    pub(crate) fn leave(&mut self, path: &Path) -> bool {
        self.store(path);
        let go = !self.unsaved || self.stayed;
        self.stayed = true;
        go
    }

    #[doc = "True where the space bar itself is being typed, so that no other key may stand in for it."]
    pub(crate) const fn thumbs(&self) -> bool {
        matches!(self.game.scene(), Scene::Drill(_) | Scene::Intro(_))
    }

    #[doc = "How far the combo raises a sound, or none while the sound is off."]
    pub(crate) fn pitch(&self) -> Option<u32> {
        let raised = self.game.record().map_or(0, |record| record.tally.combo / 5);
        (!self.feel.quiet.muted).then_some(raised)
    }

    #[doc = "The save slot and the score of the run being played."]
    fn standing(&self) -> Option<(usize, u32)> {
        let (mode, cabinet, lesson) = match self.game.scene() {
            Scene::Fight(held) => (held.mode, Cabinet::Fight, held.lesson),
            Scene::Arcade(held) => (held.run.mode, held.cabinet, held.run.lesson),
            _ => return None,
        };
        let record = self.game.record().filter(|_| mode == Mode::Real)?;
        Some((cabinet.slot(lesson), record.score))
    }

    pub(crate) fn advance(&mut self, ms: u32) -> Option<Cue> {
        let feel = &mut self.feel;
        if feel.away {
            return None;
        }
        feel.clock = feel.clock.wrapping_add(ms);
        feel.flash = feel.flash.saturating_sub(ms);
        feel.shake = feel.shake.saturating_sub(ms);
        self.game.tick(ms)
    }
}
