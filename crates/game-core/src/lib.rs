#![doc = "Pure game logic: player state, lesson progression and teaching sequences. No I/O, no side effects."]
#![forbid(unsafe_code)]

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
    pub const fn first_lesson(&self) -> Lesson {
        Lesson::HomeKeys
    }
}

#[doc = "A lesson in the game."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Lesson {
    #[doc = "The home keys lesson."]
    #[default]
    HomeKeys,
}

#[doc = "A key on the keyboard."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Key {
    #[doc = "The F key."]
    #[default]
    F,
    #[doc = "The J key."]
    J,
}

#[doc = "A stage in a lesson."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stage {
    #[doc = "The drill stage."]
    #[default]
    Drill,
    #[doc = "The paddle stage."]
    Paddle,
}

#[doc = "Player progress through a lesson."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progress {
    #[doc = "The current lesson."]
    pub lesson: Lesson,
    #[doc = "The current stage."]
    pub stage: Stage,
    #[doc = "Tap count."]
    pub taps: u32,
    #[doc = "Expected key."]
    pub expected: Option<Key>,
}

impl Progress {
    #[doc = "Creates new progress."]
    #[must_use]
    pub const fn new() -> Self {
        Self { lesson: Lesson::HomeKeys, stage: Stage::Drill, taps: 0, expected: Some(Key::F) }
    }

    #[doc = "Returns true if the home drill is passed."]
    #[must_use]
    pub const fn is_home_drill_passed(&self) -> bool {
        matches!(self.stage, Stage::Drill) && self.taps >= 20
    }

    #[doc = "Returns true if the lesson is complete."]
    #[must_use]
    pub const fn is_complete(&self) -> bool {
        matches!(self.stage, Stage::Paddle) && self.taps >= 20
    }
}

#[doc = "Returns true if the key is expected."]
#[must_use]
pub const fn key_is_expected(expected: Option<Key>, key: Key) -> bool {
    matches!((expected, key), (Some(Key::F), Key::F) | (Some(Key::J), Key::J))
}

#[doc = "The other home key of the pair."]
#[must_use]
pub const fn other_key(key: Key) -> Key {
    match key {
        Key::F => Key::J,
        Key::J => Key::F,
    }
}

#[doc = "Applies one counted tap."]
#[must_use]
pub const fn tap(progress: &Progress, key: Key) -> Progress {
    Progress { taps: progress.taps.saturating_add(1), expected: Some(other_key(key)), ..*progress }
}

#[doc = "Starts the paddle stage from a passed drill."]
#[must_use]
pub const fn enter_paddle(progress: &Progress) -> Progress {
    Progress { stage: Stage::Paddle, taps: 0, expected: Some(Key::F), ..*progress }
}

#[doc = "Processes the next key tap."]
#[must_use]
pub const fn next(progress: &Progress, key: Key) -> Progress {
    let tapped = tap(progress, key);
    if !key_is_expected(progress.expected, key) {
        return *progress;
    }
    if tapped.is_home_drill_passed() {
        return enter_paddle(progress);
    }
    tapped
}

#[doc = "Advances to the next lesson if possible."]
#[must_use]
pub const fn advance_lesson(progress: &Progress) -> Option<Progress> {
    if progress.is_complete() { None } else { Some(*progress) }
}

#[cfg(test)]
mod tests;
