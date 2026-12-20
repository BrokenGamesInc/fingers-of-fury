use crate::{Board, Key, Lesson};

#[doc = "The tap count the bot gives one lesson to finish, well past the taps a lesson can need."]
pub const GUARD: u32 = 400;

#[doc = "The key a bot taps: the key the lesson asks for, so a bot plays by the rules a player is held to and can never tap a key the round would ignore."]
#[must_use]
pub const fn bot_key(lesson: &Lesson) -> Key {
    lesson.asked()
}

#[doc = "Plays a whole lesson to its end with no player, and reports how far it got."]
#[must_use]
pub fn bot_play(mut lesson: Lesson) -> Bot {
    let mut guard = 0;
    while !lesson.done() && guard < GUARD {
        lesson.tap(bot_key(&lesson));
        guard += 1;
    }
    Bot { taps: guard, lesson }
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

    #[doc = "True when the bot reached the end with every round won."]
    #[must_use]
    pub const fn passed(&self) -> bool {
        self.lesson.passed()
    }
}
