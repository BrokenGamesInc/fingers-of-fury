use crate::breaker::{steps_left, steps_right};
use crate::keys::row_keys;
use crate::{Board, Key, Lesson};

#[doc = "The tap count the bot gives one lesson to finish, well past the taps a lesson can need."]
pub const GUARD: u32 = 400;

#[doc = "The key a bot taps. It reads the board and the catch and decides for itself, rather than asking the lesson what it would have asked."]
#[must_use]
pub fn bot_key(lesson: &Lesson) -> Key {
    if lesson.catch_open() {
        lesson.catch.asks()
    } else if lesson.stage.playing() {
        toward_ball(lesson)
    } else {
        lesson.key()
    }
}

#[doc = "The key that steps the paddle toward the ball, chosen from the keys of the lesson's own row."]
#[must_use]
fn toward_ball(lesson: &Lesson) -> Key {
    let gap = lesson.board.ball.column - lesson.board.paddle;
    if gap == 0 {
        return lesson.key();
    }
    reached(lesson, gap)
}

#[doc = "The key of the row that steps the paddle the way the gap needs, or the key the round asks for when the row has no such key."]
#[must_use]
fn reached(lesson: &Lesson, gap: i32) -> Key {
    let Some(key) = first_of(row_keys(lesson.id), gap) else { return crate::round::toward(lesson) };
    if points(key, gap) { key } else { crate::round::toward(lesson) }
}

#[doc = "The first key of a row that steps the paddle the way a gap of this size needs."]
#[must_use]
fn first_of(keys: [Key; 10], gap: i32) -> Option<Key> {
    keys.into_iter().find(|key| points(*key, gap))
}

#[doc = "True when the key steps the paddle the way a gap of this size needs."]
#[must_use]
const fn points(key: Key, gap: i32) -> bool {
    if gap > 0 { steps_right(key) } else { steps_left(key) }
}

#[doc = "Plays a whole lesson to its end with no player, and reports how far it got."]
#[must_use]
pub fn bot_play(lesson: Lesson) -> Bot {
    play(lesson)
}

#[doc = "Plays one whole lesson to its end, counting every tap it makes."]
#[must_use]
pub fn play(lesson: Lesson) -> Bot {
    let mut played = lesson;
    let mut taps = 0;
    while !played.done() && taps < GUARD {
        let key = bot_key(&played);
        played.tap(key);
        taps += 1;
    }
    Bot { lesson: played, taps }
}

#[doc = "The board a round starts on, for the bot to work from."]
#[must_use]
pub const fn bot_board(step: usize) -> Board {
    crate::round::round_for(step)
}

#[doc = "What a bot run reached."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bot {
    #[doc = "The lesson the bot reached."]
    pub lesson: Lesson,
    #[doc = "How many taps the bot made before the lesson ended or the guard ran out."]
    pub taps: u32,
}

impl Bot {
    #[doc = "True when the bot reached the end of the lesson."]
    #[must_use]
    pub const fn done(&self) -> bool {
        self.lesson.done()
    }

    #[doc = "True when the bot reached the end with every round and catch it opened won."]
    #[must_use]
    pub const fn passed(&self) -> bool {
        self.lesson.passed()
    }
}
