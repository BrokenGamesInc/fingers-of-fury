#![forbid(unsafe_code)]
#![doc = "The first lesson as pure logic: hand placement, the falling star rounds and the score."]

mod data;
mod game;
mod hands;
mod rng;
mod round;
mod score;

pub use crate::data::{number, text};
pub use crate::game::{Game, Scene};
pub use crate::hands::{Hands, Placing};
pub use crate::round::{Ball, Round};
pub use crate::score::Score;

#[doc = "Which hand a key belongs to."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    #[doc = "The left pointing finger."]
    Left,
    #[doc = "The right pointing finger."]
    Right,
}

#[doc = "A key as the game sees it."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    #[doc = "A letter, in upper case ASCII."]
    Letter(u8),
    #[doc = "The space bar."]
    Space,
    #[doc = "The escape key."]
    Escape,
}

#[doc = "Something that happened, for the front end to sound."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    #[doc = "A step of hand placement was done."]
    Placed,
    #[doc = "A star was caught."]
    Catch,
    #[doc = "A caught star reached the wall and broke a brick."]
    Break,
    #[doc = "A wrong key was pressed."]
    Wrong,
    #[doc = "A star reached the floor."]
    Drop,
    #[doc = "A round was finished."]
    Clear,
}
