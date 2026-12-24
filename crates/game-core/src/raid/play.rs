use super::{Mood, Raid};
use crate::Cue;
use crate::arcade::Rules;
use crate::codes::{Coded, tidy};
use crate::run::Run;

const RUN: i32 = 260;
const EDGES: (i32, i32) = (12_000, 308_000);
const THROW_MS: u32 = 140;

impl Rules for Raid {
    fn press(&mut self, key: u8, run: &mut Run) -> Option<Cue> {
        (!self.raiders.is_empty()).then(|| self.type_key(key, run))
    }

    fn tick(&mut self, ms: u32, run: &mut Run) -> Option<Cue> {
        self.follow(ms);
        self.float(ms, run);
        let moved = if run.boss() { self.crawl(ms, run) } else { self.march(ms, run) };
        let bomb = self.bombard(ms, run);
        let crow = self.swoop(ms, run);
        let codes = self.codes();
        tidy(&mut self.typed, &codes);
        [crow, bomb, moved].into_iter().flatten().max_by_key(|cue| *cue == Cue::Hurt)
    }

    fn unleash(&mut self, run: &mut Run) {
        self.sweep(run);
    }

    fn cleared(&self) -> bool {
        self.raiders.is_empty()
    }

    fn wanted(&self) -> Option<u8> {
        self.next_key()
    }

    fn midway(&self) -> Option<u8> {
        let mut diving = self.raiders.iter().filter(|held| held.mood != Mood::Marching);
        let waits = diving.any(|held| held.code.starts_with(&self.typed));
        self.typed.last().copied().filter(|_| !waits)
    }
}

impl Raid {
    fn follow(&mut self, ms: u32) {
        let reach = RUN * i32::try_from(ms).unwrap_or(0);
        let goal = self.goal.clamp(EDGES.0, EDGES.1);
        self.hero += (goal - self.hero).clamp(-reach, reach);
        if let Some((_, age)) = &mut self.throw {
            *age += ms;
        }
        self.throw.take_if(|(_, age)| *age > THROW_MS);
    }
}
