use super::march::raider;
use super::{LINE, Raid, Raider, Rank};
use crate::Cue;
use crate::run::Run;
use crate::spark::Spot;

const REACH: i32 = 272_000;
const EDGE: i32 = 24_000;
const TOP: i32 = 50_000;
const DROP: i32 = 13_000;
const APART: i32 = 15_000;

pub(super) fn scales(run: &Run) -> Vec<Raider> {
    (0..7 + run.grade() / 2).map(|at| raider((at, 0), Rank::Scale)).collect()
}

#[doc = "The place on the dragon's path after so far a crawl: to and fro, one row lower at each edge."]
const fn path(far: i32) -> Spot {
    let far = if far < 0 { 0 } else { far };
    let (row, along) = (far / REACH, far % REACH);
    let x = if row % 2 == 0 { EDGE + along } else { EDGE + REACH - along };
    (x, TOP + row * DROP)
}

impl Raid {
    pub(super) fn crawl(&mut self, ms: u32, run: &mut Run) -> Option<Cue> {
        self.uncoil(ms, run.grade());
        if self.raiders.iter().all(|held| held.at.1 < LINE) {
            return None;
        }
        self.crawl = 0;
        Some(run.pain((self.hero, LINE)))
    }

    #[doc = "The shorter the dragon, the faster it crawls."]
    fn uncoil(&mut self, ms: u32, grade: i32) {
        let left = i32::try_from(self.raiders.len()).unwrap_or(1);
        let speed = 40 + 2 * grade + 60 / left.max(1);
        self.crawl += speed * i32::try_from(ms).unwrap_or(0);
        for held in &mut self.raiders {
            held.at = path(self.crawl - held.home.0 * APART);
        }
    }
}
