use std::env::var_os;
use std::path::PathBuf;

const FOLDER: &str = "finger-of-fury";

#[doc = "The save file of this user, or a file beside the game when the system names no home."]
#[must_use]
pub fn path() -> PathBuf {
    let base = var_os("APPDATA").or_else(|| var_os("XDG_DATA_HOME")).map(PathBuf::from);
    let base = base.or_else(|| var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    base.map_or_else(|| PathBuf::from("save.txt"), |base| base.join(FOLDER).join("save.txt"))
}
