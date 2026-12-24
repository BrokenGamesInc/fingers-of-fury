#![forbid(unsafe_code)]
#![doc = "The lessons and the arcade games as pure logic, and the training for them."]

mod arcade;
mod coach;
mod codes;
mod data;
mod drill;
mod fight;
mod foe;
mod game;
mod habits;
mod health;
mod intro;
pub mod maze;
mod past;
mod pool;
mod practice;
mod quiz;
pub mod raid;
mod record;
mod report;
mod ring;
mod rng;
mod run;
mod spark;
mod tally;
mod title;
mod trouble;
pub mod wall;

pub use crate::arcade::{Arcade, Board, Cabinet};
pub use crate::coach::Coach;
pub use crate::data::{
    ROWS, THUMB, WORLD, finger_of, keys_of, lesson_count, lesson_of, new_keys, row_of, text,
};
pub use crate::drill::Drill;
pub use crate::fight::{Blow, Card, Fight, Mode, Technique};
pub use crate::foe::{Foe, Kind};
pub use crate::game::{Game, Scene};
pub use crate::habits::{Habits, Trace};
pub use crate::health::Health;
pub use crate::intro::Intro;
pub use crate::past::{Past, STARS};
pub use crate::practice::Practice;
pub use crate::quiz::Quiz;
pub use crate::record::{FOCUS, FURY, Record};
pub use crate::report::{Report, Task};
pub use crate::run::Run;
pub use crate::spark::{Burst, Spark, Spot};
pub use crate::tally::Tally;
pub use crate::title::Item;
pub use crate::trouble::{ENOUGH, Finding, Trouble};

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
    #[doc = "A letter in upper case ASCII, or one of the punctuation keys."]
    Letter(u8),
    #[doc = "The space bar."]
    Space,
    #[doc = "The escape key."]
    Escape,
    #[doc = "The tab key."]
    Tab,
    #[doc = "An arrow key: steps to move along the levels."]
    Move(isize),
}

impl Key {
    #[doc = "The character it types, which for the space bar is a space."]
    pub(crate) const fn typed(self) -> Option<u8> {
        match self {
            Self::Letter(letter) => Some(letter),
            Self::Space => Some(b' '),
            _ => None,
        }
    }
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
    #[doc = "The ranks took a step."]
    Step,
    #[doc = "A lamp was gathered."]
    Munch,
    #[doc = "A ball bounced."]
    Bounce,
    #[doc = "A brick broke."]
    Break,
    #[doc = "Something good was picked up."]
    Gift,
}
