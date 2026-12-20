use crate::{Lesson, LessonId};

#[doc = "A player in the system."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Player;

impl Player {
    #[doc = "Creates a new player."]
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    #[doc = "Returns the first lesson."]
    #[must_use]
    pub const fn first_lesson(&self) -> LessonId {
        LessonId::HomeKeys
    }

    #[doc = "Starts a new lesson."]
    #[must_use]
    pub const fn start(&self) -> Lesson {
        Lesson::new()
    }
}
