#![doc = "The words a streak earns: a cheer at every fifth right tap in a row, and the combo count."]

use crate::colours::ACCENT;
use crate::page::{FOOT_HIGH, SPAN};
use crate::tap::Tap;
use crate::text::{Line, line_of, place_of, wide_of};
use game_core::Lesson;

#[doc = "The cheer a tap earns, or none between milestones, after a miss or on a redraw."]
#[must_use]
pub(crate) const fn cheer_of(lesson: &Lesson, tap: Tap) -> Option<&'static str> {
    let streak = lesson.run.streak;
    if !matches!(tap, Tap::Hit) || streak == 0 || !streak.is_multiple_of(5) {
        return None;
    }
    Some(loudness(streak))
}

#[doc = "The cheer for a streak that is a multiple of five."]
#[must_use]
const fn loudness(streak: u32) -> &'static str {
    match streak {
        0..=9 => "NICE!",
        10..=19 => "GREAT!",
        _ => "FURY!",
    }
}

#[doc = "The combo count on the foot of the page, from two right taps in a row."]
#[must_use]
pub(crate) fn combo_of(lesson: &Lesson) -> Option<Line> {
    let streak = lesson.run.streak;
    let text = format!("X{streak}");
    let across = (SPAN - wide_of(&text)) / 2.0;
    (streak >= 2).then(|| line_of(text, place_of(across, FOOT_HIGH), ACCENT))
}
