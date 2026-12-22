#![doc = "The lines the front end draws over the board, one page at a time."]

use crate::hold::{held_digits, held_of};
use crate::keep::{Save, dim_of};
use crate::menu::{ITEMS, LEVELS, lesson_of};
use crate::options::{Held, NAMES as SETS, line_of as set_line};
use crate::page::{at_row, held_at, ink_of};
use crate::text::Line;
use game_core::{Lesson, Stage};

#[doc = "What a page shows besides its own text: the score a save reached, its lesson, and whether one was found."]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Show {
    #[doc = "The save the run holds."]
    pub save: Save,
}

#[doc = "A show over one save."]
#[must_use]
pub(crate) const fn show_of(save: Save) -> Show {
    Show { save }
}

#[doc = "The lines the menu page draws over the board."]
#[must_use]
pub(crate) fn menu_lines(show: Show) -> Vec<Line> {
    let mut held = vec![ink_of("FINGER OF FURY", 0)];
    for (row, one) in ITEMS.iter().enumerate() {
        let line = ink_of(one, row + 1);
        held.push(dim_of(&line, show.save));
    }
    held.push(held_at(&best_line(show.save.score), 8));
    held
}

#[doc = "The line the menu draws over the best score a save reached."]
#[must_use]
fn best_line(best: u32) -> String {
    format!("BEST SCORE {}", held_digits(best))
}

#[doc = "The lines the levels page draws over the board."]
#[must_use]
pub(crate) fn lesson_lines(show: Show) -> Vec<Line> {
    let mut held = vec![ink_of("CHOOSE A LEVEL", 0)];
    for (row, one) in LEVELS.iter().enumerate() {
        let line = held_at(&row_line(one, show), row + 1);
        held.push(line);
    }
    held.push(ink_of("M MENU", 5));
    held
}

#[doc = "One level line of the levels page, with the score the save reached on it."]
#[must_use]
fn row_line(name: &str, show: Show) -> String {
    let save = show.save;
    let lesson = lesson_of(name);
    if save.lesson == lesson {
        format!("{name} BEST {}", held_digits(save.score))
    } else {
        name.to_owned()
    }
}

#[doc = "The lines the options page draws over the board."]
#[must_use]
pub(crate) fn option_lines(held: &Held) -> Vec<Line> {
    let mut lines = vec![ink_of("OPTIONS", 0)];
    for (row, one) in SETS.iter().enumerate() {
        lines.push(held_at(&set_line(one, held), row + 1));
    }
    lines.push(ink_of("M MENU", 6));
    lines
}

#[doc = "The lines the credits page draws over the board."]
#[must_use]
pub(crate) fn credit_lines() -> Vec<Line> {
    vec![
        ink_of("FINGER OF FURY", 0),
        ink_of("A TOUCH TYPING GAME", 2),
        ink_of("MADE FOR YOUNG HANDS", 3),
        ink_of("M MENU", 6),
    ]
}

#[doc = "The lines the play page draws over the board."]
#[must_use]
pub(crate) fn play_lines(lesson: &Lesson) -> Vec<Line> {
    let stage = held_of(&stage_of(lesson));
    let ask = held_of(&ask_of(lesson));
    let score = held_of(&score_of(lesson));
    vec![
        crate::text::line_of(stage, at_row(stage, 0), crate::colours::INK),
        crate::text::line_of(ask, at_row(ask, 2), crate::colours::INK),
        crate::text::line_of(score, at_row(score, 8), crate::colours::INK),
    ]
}

#[doc = "The stage the lesson is in, as the text the frame draws."]
#[must_use]
fn stage_of(lesson: &Lesson) -> String {
    match lesson.stage {
        Stage::Teach => "TEACH".to_owned(),
        Stage::Validate => "VALIDATE".to_owned(),
        Stage::Check => "CHECK".to_owned(),
        Stage::Verify => "DRILL".to_owned(),
        Stage::Game => "GAME".to_owned(),
        _ => stage_late_of(lesson.stage),
    }
}

#[doc = "The stage the first match leaves out, as the text the frame draws."]
#[must_use]
fn stage_late_of(stage: Stage) -> String {
    match stage {
        Stage::Score => "SCORE".to_owned(),
        _ => "DONE".to_owned(),
    }
}

#[doc = "The score the lesson has reached, as the text the frame draws."]
#[must_use]
fn score_of(lesson: &Lesson) -> String {
    format!("SCORE {}", lesson.run.score())
}

#[doc = "One key the lesson asks for, as the letter the frame draws."]
#[must_use]
pub(crate) fn ask_of(lesson: &Lesson) -> String {
    game_core::letter_of(lesson.asks()).to_uppercase().to_string()
}
