use super::{BOARD, GROUND, ROOF, STAFF};
use crate::spark::Spot;

pub(super) const STEP_MS: u32 = 4;
const STEP: i32 = 4;
const RADIUS: i32 = 2_000;
#[doc = "How far under the staff a ball can still be met."]
const REACH: i32 = 8_000;

#[doc = "A ball in the air. Its speed is in pixels a second."]
#[derive(Debug, Clone)]
pub struct Ball {
    #[doc = "Where it is."]
    pub at: Spot,
    #[doc = "Speed to the right and down."]
    pub speed: (i32, i32),
    #[doc = "How many bricks it still burns through."]
    pub burning: u32,
    #[doc = "True once its lane is typed: the hero will be there to meet it."]
    pub claimed: bool,
}

impl Ball {
    pub(super) const fn served(at: Spot, speed: (i32, i32)) -> Self {
        Self { at, speed, burning: 0, claimed: false }
    }

    pub(super) fn step(&mut self, solid: &impl Fn(Spot) -> bool) -> Option<Spot> {
        let side = self.across(solid);
        self.along(solid).or(side)
    }

    fn across(&mut self, solid: &impl Fn(Spot) -> bool) -> Option<Spot> {
        let next = self.at.0 + self.speed.0 * STEP;
        let edge = (next + RADIUS * self.speed.0.signum(), self.at.1);
        let struck = (self.speed.0 != 0 && solid(edge)).then_some(edge);
        let outside = !(RADIUS..=BOARD - RADIUS).contains(&next);
        let turns = outside || (struck.is_some() && self.burning == 0);
        (self.speed.0, self.at.0) = moved(self.speed.0, (self.at.0, next), turns);
        struck
    }

    fn along(&mut self, solid: &impl Fn(Spot) -> bool) -> Option<Spot> {
        let next = self.at.1 + self.speed.1 * STEP;
        let edge = (self.at.0, next + RADIUS * self.speed.1.signum());
        let struck = solid(edge).then_some(edge);
        let turns = next < ROOF + RADIUS || (struck.is_some() && self.burning == 0);
        (self.speed.1, self.at.1) = moved(self.speed.1, (self.at.1, next), turns);
        struck
    }

    pub(super) const fn meets_staff(&self) -> bool {
        self.speed.1 > 0 && self.at.1 >= STAFF && self.at.1 < STAFF + REACH
    }

    #[doc = "True once the next step takes it out of reach of the staff."]
    pub(super) const fn gone(&self) -> bool {
        self.speed.1 > 0 && self.at.1 + self.speed.1 * STEP >= STAFF + REACH
    }

    pub(super) const fn lost(&self) -> bool {
        self.at.1 >= GROUND
    }

    #[doc = "Where the ball comes down next and in how many milliseconds, if that is soon and it can still be met."]
    pub(super) fn landing(&self, solid: &impl Fn(Spot) -> bool, within: u32) -> Option<(i32, u32)> {
        let mut ghost = Some(self.clone()).filter(|ball| !ball.gone())?;
        let steps = (0..within / STEP_MS).find(|_| ghost.is_down(solid))?;
        Some((ghost.at.0, steps * STEP_MS))
    }

    #[doc = "Says whether a ball is at the staff, or else flies it one step on."]
    fn is_down(&mut self, solid: &impl Fn(Spot) -> bool) -> bool {
        if self.speed.1 > 0 && self.at.1 >= STAFF {
            return true;
        }
        let struck = self.step(solid).is_some();
        self.burning = self.burning.saturating_sub(u32::from(struck));
        false
    }
}

#[doc = "The speed and place of a ball after a step that may turn it back."]
const fn moved(speed: i32, (here, next): (i32, i32), turns: bool) -> (i32, i32) {
    if turns { (-speed, here) } else { (speed, next) }
}
