#![doc = "The settings kept between runs: one line of two numbers beside the save file."]

use crate::options::{Held, LAYOUTS, SIZES};
use std::path::PathBuf;

#[doc = "Where the settings are kept."]
#[must_use]
pub(crate) fn path() -> PathBuf {
    game_save::path().with_file_name("settings.txt")
}

#[doc = "The settings a text holds, or the defaults for a text that is not settings."]
#[must_use]
pub(crate) fn decode(text: &str) -> Held {
    let mut parts = text.split_whitespace().map(|part| part.parse::<usize>().ok());
    let size = parts.next().flatten().filter(|at| *at < SIZES.len()).unwrap_or(0);
    let layout = parts.next().flatten().filter(|at| *at < LAYOUTS.len()).unwrap_or(0);
    Held { size, layout }
}

#[doc = "The text a set of settings is kept as."]
#[must_use]
pub(crate) fn encode(held: Held) -> String {
    format!("{} {}", held.size, held.layout)
}

#[doc = "The settings on disk, or the defaults when none were kept."]
#[must_use]
pub(crate) fn load() -> Held {
    std::fs::read_to_string(path()).map_or_else(|_| Held::default(), |text| decode(&text))
}

#[doc = "Keeps the settings on disk. A failed write is not an error the player can act on."]
pub(crate) fn store(held: Held) {
    std::fs::write(path(), encode(held)).ok();
}
