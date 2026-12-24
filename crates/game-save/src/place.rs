use std::env::var_os;
use std::ffi::OsString;
use std::path::PathBuf;

const FOLDER: &str = "finger-of-fury";

#[doc = "The save file of this user, or a file beside the game when the system names no home."]
#[must_use]
pub fn path() -> PathBuf {
    path_from(|name| var_os(name))
}

pub(crate) fn path_from(look: impl Fn(&str) -> Option<OsString>) -> PathBuf {
    let held = |name: &str| look(name).map(PathBuf::from).filter(|base| base.is_absolute());
    let base = held("APPDATA").or_else(|| held("XDG_DATA_HOME"));
    let base = base.or_else(|| held("HOME").map(|home| home.join(".local/share")));
    base.map_or_else(|| PathBuf::from("save.txt"), |base| base.join(FOLDER).join("save.txt"))
}
