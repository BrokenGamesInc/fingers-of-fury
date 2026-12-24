use crate::{Progress, decode, encode};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

#[doc = "Reads the progress a save file holds."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the read error when the file is missing or cannot be read."]
pub fn read(path: &Path) -> io::Result<Progress> {
    Ok(decode(&String::from_utf8_lossy(&fs::read(path)?)))
}

#[doc = "Writes a progress to a save file all at once: the text goes to a side file that then replaces the save, so a write cut short leaves the old save whole."]
#[doc = ""]
#[doc = "Levels and best scores the file already holds are kept, so a save that could not be read at the start is not lost."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the error when a save is there but cannot be read, or the file cannot be written."]
pub fn write(path: &Path, progress: &Progress) -> io::Result<()> {
    let held = held(path)?.joined(progress);
    opened(path)?;
    let side = side_of(path);
    flushed(&side, &encode(&held))?;
    fs::rename(&side, path)
}

#[doc = "Moves a save file aside under the first free name, so that the next save starts from nothing."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the error when the file is there but cannot be moved."]
pub fn shelve(path: &Path) -> io::Result<()> {
    let names = (1_u32..).map(|number| path.with_file_name(format!("save-old-{number}.txt")));
    let free = names.into_iter().find(|name| !name.exists()).unwrap_or_default();
    match fs::rename(path, free) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        moved => moved,
    }
}

fn held(path: &Path) -> io::Result<Progress> {
    match read(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Progress::default()),
        held => held,
    }
}

fn flushed(path: &Path, text: &str) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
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
