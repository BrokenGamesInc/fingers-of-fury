#![doc = "The brick breaker."]

mod ball;
mod bricks;
mod drops;
mod guard;
mod lanes;
mod play;
mod typed;

use crate::run::Run;

pub use ball::Ball;
pub use bricks::{BRICK, Bricks, COLUMNS};
pub use drops::{Drop, Gift};
pub use guard::Guard;
pub use lanes::Lanes;
pub use typed::CLOSE_MS;

#[doc = "The width of the board in thousandths of a pixel."]
pub const BOARD: i32 = 320_000;
#[doc = "The top of the board."]
pub const ROOF: i32 = 40_000;
#[doc = "The height the staff is held at."]
pub const STAFF: i32 = 130_000;
#[doc = "The ground, under which a ball is lost."]
pub const GROUND: i32 = 150_000;

const HALF: i32 = 22_000;
const WIDE_HALF: i32 = 34_000;
const SERVE_MS: u32 = 700;

#[doc = "The brick breaker: a hero with a staff keeps a ball in the air."]
#[derive(Debug, Clone, Default)]
pub struct Wall {
    #[doc = "The balls in play."]
    pub balls: Vec<Ball>,
    #[doc = "The bricks still standing."]
    pub bricks: Bricks,
    #[doc = "The codes on the floor."]
    pub lanes: Lanes,
    #[doc = "What is falling from broken bricks."]
    pub drops: Vec<Drop>,
    #[doc = "The boss, on its wave."]
    pub guard: Option<Guard>,
    #[doc = "Where the middle of the staff is."]
    pub hero: i32,
    #[doc = "Milliseconds the staff stays long."]
    pub long: u32,
    #[doc = "Milliseconds the balls stay slow."]
    pub slow: u32,
    goal: i32,
    wait: u32,
    owed: u32,
    returns: i32,
    idle: u32,
    speed: i32,
    crew: usize,
    sight: u32,
}

impl Wall {
    pub(crate) fn new(run: &mut Run) -> Self {
        let (bricks, lanes, grade) = (Bricks::new(run), Lanes::deal(run), run.grade());
        let guard = run.boss().then(|| Guard::new(grade));
        let (speed, sight) = (lanes::pace(run), lanes::sight(run));
        let crew = 1 + usize::from(grade > 0 && lanes::code_length(run) == 1);
        let (hero, goal, wait) = (BOARD / 2, BOARD / 2, SERVE_MS);
        let start = Self { bricks, lanes, guard, speed, crew, sight, ..Self::default() };
        Self { hero, goal, wait, ..start }
    }

    #[doc = "Half the length of the staff."]
    #[must_use]
    pub const fn half(&self) -> i32 {
        if self.long > 0 { WIDE_HALF } else { HALF }
    }

    fn pace(&self) -> i32 {
        let quick = self.speed + (self.returns * 3 / 2).min(self.speed / 2);
        if self.slow > 0 { quick * 2 / 3 } else { quick }
    }

    fn solid(&self, at: (i32, i32)) -> bool {
        self.bricks.at(at).is_some() || self.guard.as_ref().is_some_and(|guard| guard.covers(at))
    }
}
