use crate::{Progress, decode, encode, is_save};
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

#[doc = "The progress to start a game with, and true when a save was there but could not be taken: a file that is no save is put aside. An older save is taken in while there is no newer one and none has been put aside."]
#[must_use]
pub fn load(path: &Path, older: &Path) -> (Progress, bool) {
    match taken(path) {
        Ok(Some(progress)) => (progress, false),
        Ok(None) => (earlier(path, older), false),
        Err(error) => (refused(path, &error), true),
    }
}

#[doc = "Puts a file that is no save aside and gives a fresh progress in its place."]
fn refused(path: &Path, error: &io::Error) -> Progress {
    if error.kind() == ErrorKind::InvalidData {
        drop(shelve(path));
    }
    Progress::default()
}

#[doc = "What an older save holds, or nothing once a save has been put aside."]
fn earlier(path: &Path, older: &Path) -> Progress {
    let held = if aside(path, 1).exists() { None } else { taken(older).ok().flatten() };
    held.unwrap_or_default()
}

#[doc = "The progress of a save file, none when there is no file."]
fn taken(path: &Path) -> io::Result<Option<Progress>> {
    let bytes = match fs::read(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        bytes => bytes?,
    };
    let text = String::from_utf8_lossy(&bytes);
    let save = is_save(&text).then(|| Some(decode(&text)));
    save.ok_or_else(|| ErrorKind::InvalidData.into())
}

#[doc = "Writes a progress to a save file all at once: the text goes to a side file that then replaces the save, so a write cut short leaves the old save whole."]
#[doc = ""]
#[doc = "Levels and best scores the file already holds are kept, so a save that could not be read at the start is not lost."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the error when a save is there but cannot be read, or the file cannot be written."]
pub fn write(path: &Path, progress: &Progress) -> io::Result<()> {
    opened(path)?;
    let lock = File::create(path.with_extension("lock"))?;
    lock.lock()?;
    let held = held(path)?.joined(progress);
    let side = side_of(path);
    let sent = flushed(&side, &encode(&held)).and_then(|()| fs::rename(&side, path));
    sent.inspect_err(|_| drop(fs::remove_file(&side)))
}

#[doc = "Moves a save file aside under the first free name, so that the next save starts from nothing."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the error when the file is there but cannot be moved."]
pub fn shelve(path: &Path) -> io::Result<()> {
    let names = (1_u32..).map(|number| aside(path, number));
    let free = names.into_iter().find(|name| !name.exists()).unwrap_or_default();
    match fs::rename(path, free) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        moved => moved,
    }
}

#[doc = "The name a save is put aside under."]
fn aside(path: &Path, number: u32) -> PathBuf {
    path.with_file_name(format!("save-old-{number}.txt"))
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
    path.with_extension(format!("{}.tmp", std::process::id()))
}
