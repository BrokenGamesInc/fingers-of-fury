use super::{Game, Scene};

impl Game {
    #[doc = "The same game on a day, counted from 1970. A new day opens with a warm-up."]
    #[must_use]
    pub const fn on_day(mut self, today: u32) -> Self {
        self.moment.today = today;
        self
    }

    #[doc = "True while a run stands still."]
    #[must_use]
    pub const fn paused(&self) -> bool {
        self.moment.paused
    }

    #[doc = "Holds a run where it is. Pages and lessons wait for the player anyway."]
    pub const fn hold(&mut self) {
        self.moment.paused = matches!(self.scene, Scene::Fight(_) | Scene::Arcade(_));
    }

    #[doc = "The first escape pauses a run, the second one leaves it."]
    pub(super) fn step_out(&mut self) {
        let held = self.moment.paused;
        self.hold();
        if held || !self.moment.paused {
            self.moment.paused = false;
            self.leave();
        }
    }
}
