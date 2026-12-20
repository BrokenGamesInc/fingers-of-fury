#![doc = "The world the behaviour steps share, and the way one run of the game is driven."]

mod console;
mod keys;
mod stages;
mod teaching;

pub(crate) use console::{Console, run};
