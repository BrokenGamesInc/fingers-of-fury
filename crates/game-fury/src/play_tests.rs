#![doc = "Tests for the play page: every step of every lesson stays inside the board."]

use crate::frames::Page;
use crate::play::play_page;
use crate::shapes::cells_of;
use crate::text::wide_at;
use game_core::{LessonId, Stage, on};

#[doc = "The stages a step walks through."]
const STAGES: [Stage; 7] = [
    Stage::Teach,
    Stage::Validate,
    Stage::Check,
    Stage::Verify,
    Stage::Game,
    Stage::Score,
    Stage::Done,
];

#[doc = "The lessons the game has."]
const LESSONS: [LessonId; 3] = [LessonId::HomeKeys, LessonId::TopRow, LessonId::Last];

#[doc = "The play page of one lesson at one step and stage, after a right tap or a wrong one."]
fn play_at(id: LessonId, step: usize, stage: Stage, wrong: bool) -> Page {
    let mut lesson = on(id);
    lesson.step = step;
    lesson.stage = stage;
    play_page(&lesson, wrong)
}

#[doc = "The play page of every lesson, step and stage, with a right tap and a wrong one."]
fn every_play_page() -> Vec<Page> {
    let steps = (0..12).flat_map(|step| STAGES.map(|stage| (step, stage)));
    LESSONS
        .into_iter()
        .flat_map(|id| steps.clone().map(move |(step, stage)| (id, step, stage)))
        .flat_map(|(id, step, stage)| [false, true].map(|wrong| play_at(id, step, stage, wrong)))
        .collect()
}

#[test]
fn every_line_of_the_play_page_sits_inside_the_board() {
    for page in every_play_page() {
        for line in &page.lines {
            let wide = wide_at(&line.text, line.size);
            assert!(line.across >= 0.0, "{} starts inside the left edge", line.text);
            assert!(line.across + wide <= cells_of(), "{} ends inside the right edge", line.text);
            assert!(line.high >= 0.0, "{} sits above the floor", line.text);
            assert!(
                7.0_f32.mul_add(line.size, line.high) <= cells_of(),
                "{} sits under the top",
                line.text
            );
        }
    }
}

#[test]
fn every_shape_of_the_play_page_sits_inside_the_board() {
    for page in every_play_page() {
        for shape in &page.shapes {
            assert!(shape.across >= 0.0 && shape.high >= 0.0, "a shape starts on the board");
            assert!(
                shape.across + shape.wide <= cells_of() + 0.01,
                "a shape ends inside the right edge"
            );
            assert!(shape.high + shape.tall <= cells_of() + 0.01, "a shape ends under the top");
        }
    }
}
