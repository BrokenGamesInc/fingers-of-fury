#![doc = "The formation shooter."]

mod bombs;
mod dragon;
mod march;
mod play;
mod targets;

use crate::run::Run;
use crate::spark::Spot;
use std::collections::BTreeMap;

#[doc = "The line the raiders must not reach, in thousandths of a pixel."]
pub const LINE: i32 = 124_000;
#[doc = "Where the hero stands."]
pub const FEET: i32 = 150_000;
#[doc = "The middles of the four shelters."]
pub const SHELTERS: [i32; 4] = [46_000, 122_000, 198_000, 274_000];

#[doc = "What sort of raider it is."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rank {
    #[doc = "It marches."]
    Kite,
    #[doc = "It leaves the ranks and swoops."]
    Crow,
    #[doc = "It takes two codes."]
    Oni,
    #[doc = "A part of the dragon."]
    Scale,
}

#[doc = "What a raider is doing."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    #[doc = "Marching in its place."]
    Marching,
    #[doc = "Swooping at the hero for so many milliseconds, from a place."]
    Swooping(u32, Spot),
}

#[doc = "One raider. It can be shot while it shows a code."]
#[derive(Debug, Clone)]
pub struct Raider {
    #[doc = "Its column and row."]
    pub home: (i32, i32),
    #[doc = "Where it is."]
    pub at: Spot,
    #[doc = "The code that shoots it, or nothing while it sleeps."]
    pub code: Vec<u8>,
    #[doc = "Its sort."]
    pub rank: Rank,
    #[doc = "What it is doing."]
    pub mood: Mood,
    #[doc = "Codes it still takes."]
    pub hits: u32,
}

#[doc = "A bomb on its way down, or the bonus lantern on its way across."]
#[derive(Debug, Clone)]
pub struct Flyer {
    #[doc = "Where it is."]
    pub at: Spot,
    #[doc = "The code that shoots it."]
    pub code: Vec<u8>,
}

#[doc = "The formation shooter: a hero with throwing stars under a sky of raiders."]
#[derive(Debug, Clone, Default)]
pub struct Raid {
    #[doc = "The raiders left."]
    pub raiders: Vec<Raider>,
    #[doc = "The bombs in the air."]
    pub bombs: Vec<Flyer>,
    #[doc = "The bonus lantern."]
    pub lantern: Option<Flyer>,
    #[doc = "Hits each shelter still takes."]
    pub shelters: [u32; 4],
    #[doc = "Where the hero is."]
    pub hero: i32,
    #[doc = "The keys typed of a code."]
    pub typed: Vec<u8>,
    #[doc = "Steps the ranks have marched."]
    pub steps: u32,
    #[doc = "The last throw: where it went and its age."]
    pub throw: Option<(Spot, u32)>,
    goal: i32,
    origin: Spot,
    heading: i32,
    all: usize,
    crawl: i32,
    clocks: BTreeMap<Clock, u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Clock {
    March,
    Bomb,
    Swoop,
    Lantern,
}

impl Raid {
    pub(crate) fn new(run: &mut Run) -> Self {
        let raiders = if run.boss() { dragon::scales(run) } else { march::ranks(run) };
        let clocks = [(Clock::Bomb, 3_000), (Clock::Swoop, 5_000), (Clock::Lantern, 9_000)];
        let (all, clocks) = (raiders.len(), clocks.into_iter().collect());
        let (shelters, hero, goal) = ([4; 4], 160_000, 160_000);
        let (origin, heading) = (march::ORIGIN, 1);
        let start = Self { raiders, shelters, hero, goal, origin, heading, ..Self::default() };
        Self { all, clocks, ..start }.drawn_up(run)
    }

    fn drawn_up(mut self, run: &mut Run) -> Self {
        self.place();
        self.wake(run);
        self
    }

    #[doc = "Moves a clock on and says whether it has just struck; it strikes again after so many milliseconds."]
    fn due(&mut self, clock: Clock, (ms, every): (u32, u32)) -> bool {
        let left = self.clocks.entry(clock).or_insert(every);
        *left = left.saturating_sub(ms);
        let struck = *left == 0;
        if struck {
            *left = every;
        }
        struck
    }
}
