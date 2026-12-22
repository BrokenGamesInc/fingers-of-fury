use crate::{Progress, decode, encode};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[doc = "The file a player's progress is saved in, relative to the directory the game runs in."]
#[must_use]
pub fn path() -> &'static Path {
    Path::new("save.txt")
}

#[doc = "Reads the progress a save file holds."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the read error when the file is missing or cannot be read."]
pub fn read(path: &Path) -> io::Result<Progress> {
    Ok(decode(&fs::read_to_string(path)?))
}

#[doc = "Writes a progress to a save file all at once: the text goes to a side file that then replaces the save, so a write cut short leaves the old save whole."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the write error when the file cannot be written."]
pub fn write(path: &Path, progress: Progress) -> io::Result<()> {
    opened(path)?;
    let side = side_of(path);
    fs::write(&side, encode(progress))?;
    fs::rename(&side, path)
}

#[doc = "Makes the directory a save file sits in."]
fn opened(path: &Path) -> io::Result<()> {
    path.parent().map_or_else(|| Ok(()), fs::create_dir_all)
}

#[doc = "The side file one save is written to before it replaces the save."]
#[must_use]
pub(crate) fn side_of(path: &Path) -> PathBuf {
    path.with_extension("tmp")
}
