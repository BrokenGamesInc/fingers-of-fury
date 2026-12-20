#![doc = "Pure game logic: player state, lesson progression, teaching sequences, scoring and the block breaker. No I/O, no side effects."]
#![forbid(unsafe_code)]

mod board;
mod bot;
mod breaker;
mod catch;
mod command;
mod fresh;
mod keys;
mod lesson;
mod letters;
mod pairs;
mod round;
mod score;
mod scoring;
mod stage;
mod step;
mod teach;
mod words;

pub use crate::board::{
    Ball, Board, clamp, closer, distance, drop_ball, next_column, settle, tap_key, tap_paddle,
};
pub use crate::bot::{Bot, GUARD, bot_board, bot_key, bot_play, play};
pub use crate::breaker::{
    COLUMNS, Column, LIVES, MIDDLE, ROWS, Wall, left_of_home, steps_left, steps_right,
};
pub use crate::catch::{Catch, rows};
pub use crate::command::{Command, command_of, is_command};
pub use crate::fresh::on;
pub use crate::keys::{
    BOTTOM_KEYS, HOME_KEYS, TOP_KEYS, finger_of, keys_of, keys_of_bottom, keys_of_home,
    keys_of_top, row_has, row_keys, steer_left, steer_right, steps_of,
};
pub use crate::lesson::{Lesson, STEP_TAPS};
pub use crate::letters::{key_of_byte, letter_of};
pub use crate::pairs::{other, other_home};
pub use crate::round::{round_for, round_keys, round_play};
pub use crate::score::Run;
pub use crate::stage::Stage;
pub use crate::step::{bottom_step_key, learned, row_step_key, step_key, top_step_key};
pub use crate::teach::{
    Step, drill_sequence, finger_for, home_key_set, home_steps, step_finger, taught_keys,
};
pub use crate::words::{CATCH, Word, words_of};

#[doc = "The first step: the resting position is already taken, so it teaches nothing."]
pub const FIRST: usize = 1;

#[doc = "The last step the home row lesson teaches: the two index spread keys close the row."]
pub const LAST: usize = 9;

#[doc = "A finger of either hand."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Finger {
    #[doc = "The left little finger."]
    #[default]
    LeftPinky,
    #[doc = "The left ring finger."]
    LeftRing,
    #[doc = "The left middle finger."]
    LeftMiddle,
    #[doc = "The left index finger."]
    LeftIndex,
    #[doc = "The right index finger."]
    RightIndex,
    #[doc = "The right middle finger."]
    RightMiddle,
    #[doc = "The right ring finger."]
    RightRing,
    #[doc = "The right little finger."]
    RightPinky,
}

#[doc = "Which lesson a player is on."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LessonId {
    #[doc = "The home row lesson."]
    #[default]
    HomeKeys,
    #[doc = "The top row lesson."]
    TopRow,
    #[doc = "The last lesson in this slice."]
    Last,
}

impl LessonId {
    #[doc = "The lesson that follows, or None past the last one."]
    #[must_use]
    pub const fn next(&self) -> Option<Self> {
        match self {
            Self::HomeKeys => Some(Self::TopRow),
            Self::TopRow => Some(Self::Last),
            Self::Last => None,
        }
    }

    #[doc = "True when the lesson teaches the top row rather than the home row."]
    #[must_use]
    pub const fn teaches_top_row(&self) -> bool {
        !matches!(self, Self::HomeKeys)
    }

    #[doc = "True when the lesson teaches the bottom row."]
    #[must_use]
    pub const fn teaches_bottom_row(&self) -> bool {
        matches!(self, Self::Last)
    }
}

#[doc = "A key on the keyboard."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Key {
    #[doc = "The A key."]
    A,
    #[doc = "The B key."]
    B,
    #[doc = "The C key."]
    C,
    #[doc = "The D key."]
    D,
    #[doc = "The E key."]
    E,
    #[doc = "The F key."]
    #[default]
    F,
    #[doc = "The G key."]
    G,
    #[doc = "The H key."]
    H,
    #[doc = "The I key."]
    I,
    #[doc = "The J key."]
    J,
    #[doc = "The K key."]
    K,
    #[doc = "The L key."]
    L,
    #[doc = "The M key."]
    M,
    #[doc = "The N key."]
    N,
    #[doc = "The O key."]
    O,
    #[doc = "The P key."]
    P,
    #[doc = "The Q key."]
    Q,
    #[doc = "The R key."]
    R,
    #[doc = "The S key."]
    S,
    #[doc = "The T key."]
    T,
    #[doc = "The U key."]
    U,
    #[doc = "The V key."]
    V,
    #[doc = "The W key."]
    W,
    #[doc = "The X key."]
    X,
    #[doc = "The Y key."]
    Y,
    #[doc = "The Z key."]
    Z,
}

#[cfg(test)]
mod bot_tests;
#[cfg(test)]
mod breaker_tests;
#[cfg(test)]
mod catch_lesson_tests;
#[cfg(test)]
mod catch_tests;
#[cfg(test)]
mod continuation_tests;
#[cfg(test)]
mod lesson_keys_tests;
#[cfg(test)]
mod lesson_moves_tests;
#[cfg(test)]
mod lesson_tests;
#[cfg(test)]
mod score_tests;
#[cfg(test)]
mod steer_tests;
#[cfg(test)]
mod teach_tests;
#[cfg(test)]
mod tests;
