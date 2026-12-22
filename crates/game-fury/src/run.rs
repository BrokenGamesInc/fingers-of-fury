#![doc = "The progress a screen opens on, and the size the window opens at."]

use game_save::{Progress, path, read};

#[doc = "The width the window opens at, before the first resize."]
pub(crate) const OPEN_WIDE: f32 = 960.0;

#[doc = "The height the window opens at, before the first resize."]
pub(crate) const OPEN_TALL: f32 = 600.0;

#[doc = "The progress a screen opens on: the save on disk, or a fresh one."]
#[must_use]
pub(crate) fn saved() -> Progress {
    read(path()).unwrap_or_default()
}
