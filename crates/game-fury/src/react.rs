use crate::view::Shown;
use game_core::{Cue, Mode, Scene};

const FLASH_MS: u32 = 200;
const SHAKE_MS: u32 = 240;

impl Shown {
    pub(crate) const fn react(&mut self, cue: Cue) {
        match cue {
            Cue::Wrong => self.feel.flash = FLASH_MS,
            Cue::Hurt => {
                self.feel.flash = FLASH_MS;
                self.feel.shake = SHAKE_MS;
            }
            _ => {}
        }
    }

    pub(crate) fn keep(&mut self) -> bool {
        let before = self.progress.clone();
        self.record();
        before != self.progress
    }

    fn record(&mut self) {
        let Scene::Report(report) = self.game.scene() else { return };
        if report.mode == Some(Mode::Real) {
            self.progress.record(self.game.unlocked(), (report.lesson, report.score));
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
