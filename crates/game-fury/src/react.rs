use crate::view::Shown;
use game_core::{Cue, Mode, Scene};

const FLASH_MS: u32 = 200;
const SHAKE_MS: u32 = 240;

impl Shown {
    pub(crate) const fn react(&mut self, cue: Cue) {
        match cue {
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

    fn record(&mut self) {
        let opened = self.game.unlocked() > self.progress.unlocked;
        match self.game.scene() {
            Scene::Report(report) if report.mode == Some(Mode::Real) => {
                self.progress.record(self.game.unlocked(), (report.lesson, report.score));
            }
            _ => self.opened(opened),
        }
    }

    fn opened(&mut self, newly: bool) {
        if newly {
            self.bank();
        }
    }

    pub(crate) fn bank(&mut self) -> bool {
        let before = self.progress.clone();
        if let Scene::Fight(fight) = self.game.scene()
            && fight.mode == Mode::Real
        {
            self.progress.record(self.game.unlocked(), (fight.lesson, fight.record.score));
        }
        before != self.progress
    }

    pub(crate) fn step(&self) -> u32 {
        match self.game.scene() {
            Scene::Fight(fight) => fight.record.tally.combo / 5,
            _ => 0,
        }
    }

    pub(crate) fn advance(&mut self, ms: u32) -> Option<Cue> {
        let feel = &mut self.feel;
        feel.clock = feel.clock.wrapping_add(ms);
        feel.flash = feel.flash.saturating_sub(ms);
        feel.shake = feel.shake.saturating_sub(ms);
        self.game.tick(ms)
    }
}
