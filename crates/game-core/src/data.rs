use crate::Side;

const LESSON: &str = include_str!("../data/lesson1.txt");

#[doc = "The text the lesson data holds under a name, or nothing for an unknown name."]
#[must_use]
pub fn text(name: &str) -> &'static str {
    let mut lines = LESSON.lines().filter_map(|line| line.split_once('='));
    lines.find(|(held, _)| *held == name).map_or("", |(_, value)| value)
}

#[doc = "The number the lesson data holds under a name, or zero for an unknown name."]
#[must_use]
pub fn number(name: &str) -> u32 {
    text(name).parse().unwrap_or(0)
}

pub(crate) fn side_of(letter: u8) -> Option<Side> {
    let is = |name: &str| text(name).as_bytes() == [letter];
    if is("left") {
        return Some(Side::Left);
    }
    is("right").then_some(Side::Right)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stage {
    pub(crate) only: Option<Side>,
    pub(crate) target: u16,
}

pub(crate) fn stage(at: usize) -> Option<Stage> {
    let entry = text("stages").split(',').nth(at)?;
    let (kind, count) = entry.split_at_checked(1)?;
    let only = match kind {
        "L" => Some(Side::Left),
        "R" => Some(Side::Right),
        _ => None,
    };
    Some(Stage { only, target: count.parse().ok()? })
}
