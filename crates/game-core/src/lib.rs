#![forbid(unsafe_code)]
#![doc = "The lessons and the fight as pure logic: an arcade fight for score, and training for it."]

mod data;
mod fight;
mod foe;
mod game;
mod intro;
mod quiz;
mod report;
mod rng;
mod tally;

pub use crate::data::{finger_of, keys_of, lesson_count, new_keys, text};
pub use crate::fight::{Blow, Card, FOCUS, FURY, Fight, Mode, Record};
pub use crate::foe::{Foe, Kind};
pub use crate::game::{Game, Scene};
pub use crate::intro::Intro;
pub use crate::quiz::Quiz;
pub use crate::report::Report;
pub use crate::tally::Tally;

#[doc = "Which side of the hero something is on, which is also which hand types it."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    #[doc = "The left hand."]
    Left,
    #[doc = "The right hand."]
    Right,
}

#[doc = "A key as the game sees it."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    #[doc = "A letter or the semicolon, in upper case ASCII."]
    Letter(u8),
    #[doc = "The space bar."]
    Space,
    #[doc = "The escape key."]
    Escape,
    #[doc = "The tab key."]
    Tab,
    #[doc = "A number key."]
    Digit(u8),
}

#[doc = "Something that happened, for the front end to sound."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    #[doc = "A right key."]
    Good,
    #[doc = "A wrong key."]
    Wrong,
    #[doc = "A foe was knocked out."]
    Knockout,
    #[doc = "A foe reached the hero, or focus ran out."]
    Hurt,
    #[doc = "A wave or a phase ended."]
    Clear,
    #[doc = "The special move swept the field."]
    Fury,
}
