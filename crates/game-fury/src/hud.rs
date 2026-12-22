#![doc = "The pages the front end draws besides the lesson: menu, levels, options, credits and results."]

use crate::colours::{ACCENT, DIM};
use crate::frames::Page;
use crate::list::{Row, list_page, row_of};
use crate::menu::ITEMS;
use crate::options::Held;
use crate::page::{ink_of, tinted_of};
use crate::pages::{BACK, LEVELS, SETTINGS};
use crate::text::Line;
use game_core::{Key, Lesson, LessonId};
use game_save::Progress;

#[doc = "The row that walks a page back to the menu, on one line of the page."]
#[must_use]
fn back_row(line: usize) -> Row {
    row_of(BACK, "MENU", line)
}

#[doc = "The menu page: the six items and the best score."]
#[must_use]
pub(crate) fn menu_page(best: Progress) -> Page {
    let mut page = list_page("FINGER OF FURY", &menu_rows(best));
    page.lines.push(tinted_of(format!("BEST SCORE {}", best.score), 1, DIM));
    page
}

#[doc = "The six rows of the menu: CONTINUE stays shut until a save is found."]
#[must_use]
fn menu_rows(best: Progress) -> Vec<Row> {
    let row = |(line, (key, name)): (usize, &(Key, &'static str))| {
        row_of(*key, *name, line + 3).when(*name != "CONTINUE" || best.found)
    };
    ITEMS.iter().enumerate().map(row).collect()
}

#[doc = "How a save stands on one level: done, next in line, or not reached."]
#[must_use]
fn status_of(id: LessonId, best: Progress) -> &'static str {
    match (best.found, id.cmp(&best.lesson)) {
        (true, std::cmp::Ordering::Less) => "DONE",
        (true, std::cmp::Ordering::Equal) => "NEXT",
        _ => "",
    }
}

#[doc = "The levels page: one row per level, and the way back."]
#[must_use]
pub(crate) fn levels_page(best: Progress) -> Page {
    let mut rows: Vec<Row> = LEVELS
        .iter()
        .enumerate()
        .map(|(line, (key, id, name))| level_row(*key, (*id, name), (best, line + 2)))
        .collect();
    rows.push(back_row(6));
    list_page("CHOOSE A LEVEL", &rows)
}

#[doc = "One row of the levels page, with how the save stands on it."]
#[must_use]
fn level_row(key: Key, level: (LessonId, &str), at: (Progress, usize)) -> Row {
    let status = status_of(level.0, at.0);
    row_of(key, format!("{} {status}", level.1).trim_end().to_owned(), at.1)
}

#[doc = "The options page: the window size, the keyboard layout and the way back."]
#[must_use]
pub(crate) fn options_page(held: &Held) -> Page {
    list_page("OPTIONS", &option_rows(held))
}

#[doc = "The rows of the options page: one per setting, then the way back."]
#[must_use]
fn option_rows(held: &Held) -> Vec<Row> {
    let (wide, tall) = held.size_at();
    let texts =
        [format!("{} {wide}X{tall}", name_at(0)), format!("{} {}", name_at(1), held.layout_at())];
    let row =
        |(line, ((key, _), text)): (usize, (&(Key, &str), String))| row_of(*key, text, line + 2);
    let mut rows: Vec<Row> = SETTINGS.iter().zip(texts).enumerate().map(row).collect();
    rows.push(back_row(5));
    rows
}

#[doc = "The name of one setting of the options page."]
#[must_use]
fn name_at(at: usize) -> &'static str {
    SETTINGS.get(at).map_or("", |(_, name)| *name)
}

#[doc = "The credits page."]
#[must_use]
pub(crate) fn credits_page() -> Page {
    let mut page = list_page("FINGER OF FURY", &[back_row(7)]);
    page.lines.push(ink_of("A TOUCH TYPING GAME", 2));
    page.lines.push(ink_of("FOR YOUNG HANDS", 3));
    page.lines.push(tinted_of("TYPE WITH", 4, DIM));
    page.lines.push(tinted_of("ALL TEN FINGERS", 5, DIM));
    page
}

#[doc = "The results page: how the lesson just played went, and where to go from there."]
#[must_use]
pub(crate) fn results_page(lesson: &Lesson) -> Page {
    let title = if lesson.passed() { "LESSON COMPLETE" } else { "TRY AGAIN" };
    let mut page = list_page(title, &result_rows(lesson));
    page.lines.extend(result_lines(lesson));
    page
}

#[doc = "The rows of the results page: the next lesson when one was earned, play again, and the way back."]
#[must_use]
fn result_rows(lesson: &Lesson) -> [Row; 3] {
    let earned = lesson.passed() && lesson.next().is_some();
    [row_of(Key::N, "NEXT LESSON", 6).when(earned), row_of(Key::R, "PLAY AGAIN", 7), back_row(8)]
}

#[doc = "The score, the accuracy and a word on how it went."]
#[must_use]
fn result_lines(lesson: &Lesson) -> [Line; 3] {
    [
        ink_of(format!("SCORE {}", lesson.run.score()), 2),
        ink_of(format!("ACCURACY {} PERCENT", lesson.run.accuracy()), 3),
        tinted_of(hint_of(lesson.passed()), 4, ACCENT),
    ]
}

#[doc = "The line under the score of the results page."]
#[must_use]
const fn hint_of(passed: bool) -> &'static str {
    if passed { "WELL DONE" } else { "CATCH ALL LETTERS" }
}
