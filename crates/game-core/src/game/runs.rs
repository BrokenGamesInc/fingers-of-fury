use super::{Game, Scene};
use crate::past::stars_for;
use crate::pool::{Lean, Plan};
use crate::{Arcade, Cabinet, Drill, Fight, Habits, Mode, Practice, Tally};

const WEAK: usize = 2;

#[doc = "How far a run has climbed, and the presses made by then."]
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Climb {
    levels: u32,
    right: u32,
    wrong: u32,
}

impl Climb {
    fn accuracy_since(self, then: Self) -> u32 {
        let (right, wrong) = (self.right - then.right, self.wrong - then.wrong);
        (right * 100).checked_div(right + wrong).unwrap_or(0)
    }
}

impl Game {
    pub(super) fn seed(&mut self) -> u64 {
        let high = u64::try_from(self.rng.below(1 << 30)).unwrap_or(1);
        let low = u64::try_from(self.rng.below(1 << 30)).unwrap_or(1);
        high << 30 | low
    }

    #[doc = "A run of the player's own choice: it carries on from level to level, up to the first one with keys not learned yet."]
    pub(super) fn open_run(&mut self) {
        let mut plan = self.plan(Mode::Real);
        plan.lean.last = self.past.unlearned(self.lesson + 1).map(|lesson| lesson - 1);
        self.moment.guided = false;
        self.open_with(plan);
    }

    #[doc = "A practice round or one level of the picked game, as part of a lesson."]
    pub(super) fn open_lesson_run(&mut self, mode: Mode) {
        let mut plan = self.plan(mode);
        plan.lean.last = Some(self.lesson);
        self.moment.guided = true;
        self.open_with(plan);
    }

    fn open_with(&mut self, plan: Plan) {
        self.past.seat = u32::try_from(self.cabinet.number()).unwrap_or(0);
        self.start(self.cabinet, plan);
    }

    #[doc = "An ordinary run leans a little on what the player finds hardest."]
    fn plan(&self, mode: Mode) -> Plan {
        let habits = &self.past.habits;
        let hardest = habits.findings().first().map(|held| held.trouble.keys(habits));
        let mut keys = hardest.unwrap_or_default();
        keys.truncate(WEAK);
        Plan { lesson: self.lesson, lean: Lean { keys, ..Lean::default() }, mode }
    }

    fn start(&mut self, cabinet: Cabinet, plan: Plan) {
        self.climb = Climb::default();
        let seed = self.seed();
        self.scene = match cabinet {
            Cabinet::Fight => Scene::Fight(Box::new(Fight::new(plan, seed))),
            _ => Scene::Arcade(Box::new(Arcade::new(cabinet, plan, seed))),
        };
    }

    pub(super) fn open_drill(&mut self, practice: Practice) {
        self.since = Habits::default();
        let seed = self.seed();
        let drill = Drill::new(&practice, &self.past.habits, seed);
        self.practice = Some(practice);
        self.scene = Scene::Drill(Box::new(drill));
    }

    pub(super) fn open_scroll(&mut self) {
        let (known, seed) = (self.past.known(), self.seed());
        self.practice = None;
        self.scene = Scene::Drill(Box::new(Drill::scroll(&known, seed)));
    }

    pub(super) fn open_practice(&mut self, practice: Practice) {
        self.since = Habits::default();
        let plan = practice.plan(&self.past.habits);
        self.start(practice.cabinet, plan);
        self.practice = Some(practice);
    }

    #[doc = "The save slot of the first level, the levels beaten and the presses of a run that counts."]
    fn standing(&self) -> Option<(usize, u32, &Tally)> {
        let held = match &self.scene {
            Scene::Fight(fight) if fight.mode == Mode::Real => fight.standing(),
            Scene::Arcade(arcade) if arcade.run.mode == Mode::Real => arcade.standing(),
            _ => return None,
        };
        self.practice.is_none().then_some(held)
    }

    #[doc = "Gives stars for a boss that has just fallen, from the presses made on that level."]
    pub(super) fn climb(&mut self) {
        let Some((slot, levels, tally)) = self.standing() else { return };
        let (climb, then) = (Climb { levels, right: tally.right, wrong: tally.wrong }, self.climb);
        if levels > then.levels {
            self.climb = climb;
            let slot = slot + usize::try_from(then.levels).unwrap_or(0);
            self.past.award(slot, stars_for(climb.accuracy_since(then)));
        }
    }
}
