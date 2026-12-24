use super::{Game, Scene};
use crate::habits::Press;
use crate::{Key, Tally};

#[doc = "The last right key and the milliseconds since."]
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Beat {
    last: Option<u8>,
    ms: u32,
}

impl Beat {
    pub(super) const fn wait(&mut self, ms: u32) {
        self.ms = self.ms.saturating_add(ms);
    }
}

#[doc = "What there was to type just before a key."]
#[derive(Debug, Clone, Copy)]
pub(super) struct Sight {
    wanted: Option<u8>,
    midway: Option<u8>,
    marks: (u32, u32, usize),
}

impl Game {
    fn tally(&self) -> Option<&Tally> {
        match &self.scene {
            Scene::Quiz(quiz) => Some(&quiz.tally),
            Scene::Drill(drill) => Some(&drill.tally),
            _ => self.record().map(|record| &record.tally),
        }
    }

    fn midway(&self) -> Option<u8> {
        match &self.scene {
            Scene::Drill(drill) => drill.midway(),
            Scene::Fight(fight) => fight.midway(),
            Scene::Arcade(arcade) => arcade.midway(),
            _ => None,
        }
    }

    pub(super) fn sight(&self) -> Sight {
        let marks = self.tally().map_or((0, 0, 0), Tally::marks);
        Sight { wanted: self.wanted(), midway: self.midway(), marks }
    }

    #[doc = "Learns from a key the game has just judged. A mistake with no clear target teaches nothing, and the space bar is not judged."]
    pub(super) fn note(&mut self, key: Key, before: Sight) {
        let tally = self.tally().filter(|_| before.wanted != Some(b' '));
        let (Key::Letter(key), Some(tally)) = (key, tally) else { return };
        let ((right, wrong, clear), meant) = (tally.marks(), tally.blamed());
        if right > before.marks.0 {
            self.hit(key, before);
        } else if wrong > before.marks.1 {
            self.slip(key, (meant.filter(|_| clear > before.marks.2), before));
        }
    }

    fn hit(&mut self, key: u8, before: Sight) {
        self.judge(true);
        self.learn(Press { wanted: key, key, after: self.pause(key, before) });
        self.beat = Beat { last: Some(key), ms: 0 };
    }

    fn slip(&mut self, key: u8, (meant, before): (Option<u8>, Sight)) {
        self.judge(false);
        if let Some(wanted) = meant {
            self.learn(Press { wanted, key, after: self.pause(wanted, before) });
        }
        self.beat = Beat::default();
    }

    const fn judge(&mut self, right: bool) {
        self.past.habits.judge(right);
        self.since.judge(right);
    }

    #[doc = "The key before this one and the time since, when both belong to one run of keys."]
    fn pause(&self, key: u8, before: Sight) -> Option<(u8, u32)> {
        let goes_on = before.wanted == Some(key) && before.midway == self.beat.last;
        self.beat.last.filter(|_| goes_on).map(|last| (last, self.beat.ms))
    }

    fn learn(&mut self, press: Press) {
        self.past.habits.note(press);
        self.since.note(press);
        self.lean_again();
    }

    #[doc = "Turns a practice run to the keys that slip now."]
    fn lean_again(&mut self) {
        let Some(practice) = &self.practice else { return };
        let keys = practice.weighed(&self.past.habits);
        match &mut self.scene {
            Scene::Fight(fight) => fight.lean.keys = keys,
            Scene::Arcade(arcade) => arcade.run.lean.keys = keys,
            _ => {}
        }
    }
}
