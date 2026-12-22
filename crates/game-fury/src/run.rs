#![doc = "The parts a screen opens on, and the size the window opens at."]

use crate::draw::Draw;
use crate::options::Held;
use crate::save::{Progress, path, read};
use game_core::Lesson;

#[doc = "The width the window opens at, before the first resize."]
pub(crate) const OPEN_WIDE: f32 = 960.0;

#[doc = "The height the window opens at, before the first resize."]
pub(crate) const OPEN_TALL: f32 = 600.0;

#[doc = "The progress a screen opens on: the save on disk, or a fresh one."]
#[must_use]
pub(crate) fn saved() -> Progress {
    read(path()).unwrap_or_default()
}

#[doc = "The size the window opens at, before the first resize."]
#[must_use]
pub(crate) const fn opened_at() -> (f32, f32) {
    (OPEN_WIDE, OPEN_TALL)
}

#[doc = "The parts a fresh screen holds: its lesson, its board and its settings."]
#[must_use]
pub(crate) fn fresh() -> (Lesson, Option<Draw>, Held) {
    (Lesson::new(), None, Held::default())
}
