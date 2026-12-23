use crate::data::{Stage, number, stage};
use crate::rng::Rng;
use crate::{Cue, Score, Side};

const SERVE_MS: u32 = 400;
const STRIKE_MS: u32 = 350;
const HINTED: u16 = 4;

#[doc = "Where the one star in play is."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ball {
    #[doc = "No star yet: the next one is coming."]
    Waiting {
        #[doc = "Milliseconds waited."]
        ms: u32,
    },
    #[doc = "A star falling, waiting for one key press."]
    Falling {
        #[doc = "The lane it falls in."]
        side: Side,
        #[doc = "Milliseconds fallen."]
        ms: u32,
    },
    #[doc = "A star knocked back up at the wall."]
    Struck {
        #[doc = "The lane it was caught in."]
        side: Side,
        #[doc = "Milliseconds flown."]
        ms: u32,
        #[doc = "Milliseconds it had fallen when caught."]
        from: u32,
    },
    #[doc = "A star a wrong key spoiled: it falls and cannot be caught."]
    Spoiled {
        #[doc = "The lane it falls in."]
        side: Side,
        #[doc = "Milliseconds fallen."]
        ms: u32,
    },
}

#[doc = "One stage of the lesson being played."]
#[derive(Debug, Clone, Copy)]
pub struct Round {
    at: usize,
    stage: Stage,
    score: Score,
    ball: Ball,
    fall_ms: u32,
    rng: Rng,
    slipped: bool,
}

impl Round {
    pub(crate) fn open(at: usize, rng: Rng) -> Option<Self> {
        let stage = stage(at)?;
        let ball = Ball::Waiting { ms: 0 };
        let fall_ms = number("fall_start_ms");
        let score = Score::default();
        Some(Self { at, stage, score, ball, fall_ms, rng, slipped: false })
    }

    #[doc = "Where the star is."]
    #[must_use]
    pub const fn ball(&self) -> Ball {
        self.ball
    }

    #[doc = "How many milliseconds a star now takes to fall."]
    #[must_use]
    pub const fn fall_ms(&self) -> u32 {
        self.fall_ms
    }

    #[doc = "How long a caught star takes to reach the wall."]
    #[must_use]
    pub const fn strike_ms() -> u32 {
        STRIKE_MS
    }

    #[doc = "The catches and mistakes of this stage."]
    #[must_use]
    pub const fn score(&self) -> Score {
        self.score
    }

    #[doc = "True while the lit key and finger help: for the first stars and after a mistake."]
    #[must_use]
    pub const fn hinted(&self) -> bool {
        self.slipped || self.score.catches < HINTED
    }

    #[doc = "The catches this stage needs."]
    #[must_use]
    pub const fn target(&self) -> u16 {
        self.stage.target
    }

    pub(crate) const fn at(&self) -> usize {
        self.at
    }

    pub(crate) const fn rng(&self) -> Rng {
        self.rng
    }

    pub(crate) const fn cleared(&self) -> bool {
        self.score.catches >= self.stage.target && matches!(self.ball, Ball::Waiting { .. })
    }

    pub(crate) fn press(&mut self, pressed: Option<Side>) -> Option<Cue> {
        let Ball::Falling { side, ms } = self.ball else { return None };
        if pressed == Some(side) {
            return Some(self.caught(side, ms));
        }
        self.ball = Ball::Spoiled { side, ms };
        self.missed();
        Some(Cue::Wrong)
    }

    fn caught(&mut self, side: Side, from: u32) -> Cue {
        self.ball = Ball::Struck { side, ms: 0, from };
        self.slipped = false;
        self.score.catches += 1;
        self.fall_ms = self.fall_ms.saturating_sub(number("faster_ms")).max(number("fall_min_ms"));
        Cue::Catch
    }

    fn missed(&mut self) {
        self.slipped = true;
        self.score.mistakes += 1;
        self.fall_ms = (self.fall_ms + number("slower_ms")).min(number("fall_start_ms"));
    }

    pub(crate) fn tick(&mut self, dt: u32) -> Option<Cue> {
        match self.ball {
            Ball::Waiting { ms } => self.serve(ms + dt),
            Ball::Falling { side, ms } => return self.fall(side, ms + dt),
            Ball::Struck { side, ms, from } => return self.fly((side, from), ms + dt),
            Ball::Spoiled { side, ms } => self.sink(side, ms + dt),
        }
        None
    }

    fn serve(&mut self, ms: u32) {
        self.ball = Ball::Waiting { ms };
        if ms >= SERVE_MS {
            let side = self.stage.only.unwrap_or_else(|| self.rng.side());
            self.ball = Ball::Falling { side, ms: 0 };
        }
    }

    fn fall(&mut self, side: Side, ms: u32) -> Option<Cue> {
        self.ball = Ball::Falling { side, ms };
        if ms < self.fall_ms {
            return None;
        }
        self.ball = Ball::Waiting { ms: 0 };
        self.missed();
        Some(Cue::Drop)
    }

    const fn fly(&mut self, star: (Side, u32), ms: u32) -> Option<Cue> {
        let (side, from) = star;
        if ms < STRIKE_MS {
            self.ball = Ball::Struck { side, ms, from };
            return None;
        }
        self.ball = Ball::Waiting { ms: 0 };
        Some(Cue::Break)
    }

    const fn sink(&mut self, side: Side, ms: u32) {
        let done = ms >= self.fall_ms;
        self.ball = if done { Ball::Waiting { ms: 0 } } else { Ball::Spoiled { side, ms } };
    }
}
