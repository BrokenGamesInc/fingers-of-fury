use game_core::LessonId;
use std::fs;
use std::io;
use std::path::Path;

#[doc = "How far a player has got: the lesson they are on and the score they reached."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Progress {
    #[doc = "The lesson the player is on."]
    pub lesson: LessonId,
    #[doc = "The best score the player reached."]
    pub score: u32,
}

impl Progress {
    #[doc = "The best score a save has reached, kept when a later one is lower."]
    #[must_use]
    pub(crate) const fn better(self, score: u32) -> u32 {
        if self.score < score { score } else { self.score }
    }
}

#[doc = "The lesson a saved name stands for, or the first one when the name is unknown."]
#[must_use]
pub(crate) fn lesson_of(text: &str) -> LessonId {
    match text {
        "TopRow" => LessonId::TopRow,
        "Last" => LessonId::Last,
        _ => LessonId::HomeKeys,
    }
}

#[doc = "The text a progress saves as: its lesson and its score, one line."]
#[must_use]
pub(crate) fn encode(progress: Progress) -> String {
    format!("{} {}", name_of(progress.lesson), progress.score)
}

#[doc = "The progress a saved text holds, or a fresh one when the text is not a save."]
#[must_use]
pub(crate) fn decode(text: &str) -> Progress {
    let mut parts = text.split_whitespace();
    let lesson = lesson_of(parts.next().unwrap_or(""));
    let score = parts.next().unwrap_or("0").parse().unwrap_or(0);
    Progress { lesson, score }
}

#[doc = "The name a lesson saves under."]
#[must_use]
pub(crate) const fn name_of(lesson: LessonId) -> &'static str {
    match lesson {
        LessonId::HomeKeys => "HomeKeys",
        LessonId::TopRow => "TopRow",
        LessonId::Last => "Last",
    }
}

#[doc = "Writes a progress to a save file, making its directory when it is missing."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the write error when the file cannot be written."]
pub(crate) fn write(path: &Path, progress: Progress) -> io::Result<()> {
    opened(path)?;
    fs::write(path, encode(progress))
}

#[doc = "Makes the directory a save file sits in."]
fn opened(path: &Path) -> io::Result<()> {
    path.parent().map_or_else(|| Ok(()), fs::create_dir_all)
}

#[doc = "Reads the progress a save file holds, or a fresh one when there is none."]
#[doc = ""]
#[doc = "# Errors"]
#[doc = "Returns the read error when the file cannot be read."]
pub(crate) fn read(path: &Path) -> io::Result<Progress> {
    let text = fs::read_to_string(path)?;
    Ok(decode(&text))
}
