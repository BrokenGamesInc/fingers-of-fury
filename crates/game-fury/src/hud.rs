#![doc = "The text lines the front end draws over the board, one page at a time."]

use crate::hold::{held_digits, held_of};
use crate::text::{Line, place_of};
use game_core::{Lesson, LessonId, Stage, lesson_name};

#[doc = "What a page shows besides its own text: the score a save reached and its lesson."]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Show {
    #[doc = "The best score the save reached."]
    pub best: u32,
    #[doc = "The lesson the save reached."]
    pub saved: LessonId,
}

#[doc = "A show over one save."]
#[must_use]
pub(crate) const fn show_of(best: u32, saved: LessonId) -> Show {
    Show { best, saved }
}

#[doc = "The lines the menu page draws."]
#[must_use]
pub(crate) fn menu_lines(show: Show) -> Vec<Line> {
    let title = line_at("FINGER OF FURY", place_of(2.0, 8.0));
    let play = line_at("PRESS S TO PLAY", place_of(2.0, 6.5));
    let again = line_at("PRESS C TO CONTINUE", place_of(2.0, 5.5));
    let best = line_at(held_of(&best_line(show.best)), place_of(2.0, 4.5));
    let name = line_at(held_of(&saved_line(lesson_name(show.saved))), place_of(2.0, 3.5));
    let quit = line_at("PRESS X TO QUIT", place_of(2.0, 2.5));
    vec![title, play, again, best, name, quit]
}

#[doc = "The line the menu draws over the best score a save reached."]
#[must_use]
fn best_line(best: u32) -> String {
    format!("BEST SCORE {}", held_digits(best))
}

#[doc = "The line the menu draws over the lesson a save reached."]
#[must_use]
fn saved_line(saved: &str) -> String {
    format!("SAVED LESSON {saved}")
}

#[doc = "The lines the lessons page draws."]
#[must_use]
pub(crate) fn lesson_lines(show: Show) -> Vec<Line> {
    let title = line_at("CHOOSE A LESSON", place_of(1.5, 8.0));
    let home = line_at(held_of(&row_line("H HOME ROW", show)), place_of(2.0, 6.5));
    let top = line_at(held_of(&row_line("T TOP ROW", show)), place_of(2.0, 5.5));
    let last = line_at(held_of(&row_line("B LAST ROW", show)), place_of(2.0, 4.5));
    let back = line_at("M MENU", place_of(2.0, 3.0));
    vec![title, home, top, last, back]
}

#[doc = "One lesson line of the lessons page, with the score the save reached on it."]
#[must_use]
fn row_line(name: &'static str, show: Show) -> String {
    let Show { best, saved } = show;
    if row_of(name) == saved { best_on(name, best) } else { name.to_owned() }
}

#[doc = "The lesson one lesson line of the lessons page names."]
#[must_use]
fn row_of(name: &'static str) -> LessonId {
    match name {
        "T TOP ROW" => LessonId::TopRow,
        "B LAST ROW" => LessonId::Last,
        _ => LessonId::HomeKeys,
    }
}

#[doc = "One lesson line, with the score the save reached on it."]
#[must_use]
fn best_on(name: &'static str, best: u32) -> String {
    format!("{name} BEST {}", held_digits(best))
}

#[doc = "The lines the play page draws over the board."]
#[must_use]
pub(crate) fn play_lines(lesson: &Lesson) -> Vec<Line> {
    let stage = line_at(held_of(&stage_of(lesson)), place_of(0.5, 8.5));
    let key = line_at(held_of(&ask_of(lesson)), place_of(3.0, 6.0));
    let score = line_at(held_of(&score_of(lesson)), place_of(0.5, 4.5));
    vec![stage, key, score]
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

#[doc = "One line of text, in the place the page puts it, drawn in the ink colour."]
#[must_use]
const fn line_at(text: &'static str, place: crate::text::Place) -> Line {
    crate::text::line_of(text, place, crate::colours::INK)
}

#[doc = "One key the lesson asks for, as the letter the frame draws."]
#[must_use]
pub(crate) fn ask_of(lesson: &Lesson) -> String {
    game_core::letter_of(lesson.asks()).to_uppercase().to_string()
}
