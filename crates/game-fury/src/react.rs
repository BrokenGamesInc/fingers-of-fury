use crate::view::Shown;
use game_core::{Cue, Scene};

const FLASH_MS: u32 = 200;
const BURST_MS: u32 = 300;

impl Shown {
    pub(crate) fn react(&mut self, cue: Cue) -> bool {
        match cue {
            Cue::Wrong | Cue::Drop => self.feel.flash = FLASH_MS,
            Cue::Break => self.feel.burst = BURST_MS,
            Cue::Clear => return self.keep(),
            Cue::Placed | Cue::Catch => {}
        }
        false
    }

    fn keep(&mut self) -> bool {
        let Scene::Result(score) = self.game.scene() else { return false };
        self.progress = self.progress.with(score.passed(), score.percent());
        true
    }

    pub(crate) fn advance(&mut self, ms: u32) -> Option<Cue> {
        let feel = &mut self.feel;
        feel.clock = feel.clock.wrapping_add(ms);
        feel.flash = feel.flash.saturating_sub(ms);
        feel.burst = feel.burst.saturating_sub(ms);
        self.game.tick(ms)
    }
}
