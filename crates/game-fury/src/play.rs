#![doc = "The play page: the wall, the keyboard, the key the lesson asks for and the numbers around them."]

use crate::colours::{ACCENT, BAD, DIM, INK};
use crate::fingers::{name_of, tint_of};
use crate::frames::Page;
use crate::page::{SPAN, tinted_of};
use crate::shapes::{ROWS, Spot, ball_spot, pad_spot, row_spots};
use crate::text::{Line, line_of, place_of, wide_at};
use crate::view::{View, stood, view_of};
use game_core::{Lesson, Stage, finger_of, letter_of};

#[doc = "How many cells one pixel of the big letter is."]
const BIG: f32 = 0.14;

#[doc = "How high the big letter sits above the floor, in cells."]
const BIG_HIGH: f32 = 2.65;

#[doc = "How high the prompt sits above the floor, in cells."]
const PROMPT_HIGH: f32 = 6.1;

#[doc = "How high the name of the finger sits above the floor, in cells."]
const FINGER_HIGH: f32 = 2.2;

#[doc = "How high the header sits above the floor, in cells."]
const HEADER_HIGH: f32 = 6.55;

#[doc = "How far the header and the footer stand in from the edge of the board, in cells."]
const EDGE: f32 = 0.15;

#[doc = "The page of one lesson being played, and whether the last tap was wrong."]
#[must_use]
pub(crate) fn play_page(lesson: &Lesson, wrong: bool) -> Page {
    let (mut shapes, mut lines) = crate::keyboard::caps_of(lesson);
    shapes.extend(breaker_of(&view_of(lesson)));
    lines.extend(header_of(lesson));
    lines.extend(ask_of(lesson, wrong));
    lines.push(finger_line(lesson));
    lines.extend(footer_of(lesson));
    Page { shapes, lines, touches: Vec::new() }
}

#[doc = "The boxes of the wall, the paddle and the ball."]
#[must_use]
fn breaker_of(view: &View) -> Vec<Spot> {
    let stood = stood(view.wall);
    let wall = (0..ROWS).flat_map(row_spots).zip(stood.into_iter().cycle());
    let blocks = wall.filter(|(_, up)| *up).map(|(spot, _)| spot);
    let ball = (!view.fallen).then(|| ball_spot(view.ball));
    blocks.chain([pad_spot(view.paddle)]).chain(ball).collect()
}

#[doc = "The step and the score, on the top line of the board."]
#[must_use]
fn header_of(lesson: &Lesson) -> [Line; 2] {
    let step = format!("STEP {}/{}", lesson.step, lesson.steps());
    let score = format!("SCORE {}", lesson.run.score());
    let right = SPAN - EDGE - wide_at(&score, crate::text::PIXEL);
    [
        line_of(step, place_of(EDGE, HEADER_HIGH), INK),
        line_of(score, place_of(right, HEADER_HIGH), INK),
    ]
}

#[doc = "What the player is asked to do now."]
#[must_use]
fn prompt_of(lesson: &Lesson) -> String {
    if lesson.catch_open() {
        return "CATCH THE WORD".to_owned();
    }
    stage_prompt(lesson.stage, lesson.left())
}

#[doc = "What the player is asked to do in one stage of a step."]
#[must_use]
fn stage_prompt(stage: Stage, left: usize) -> String {
    match stage {
        Stage::Teach => "FIND THIS KEY".to_owned(),
        Stage::Validate => "NOW AGAIN".to_owned(),
        Stage::Check => "ONE MORE TIME".to_owned(),
        Stage::Verify => format!("DRILL {left} MORE"),
        Stage::Game => "STEER THE PADDLE".to_owned(),
        _ => "TAP TO GO ON".to_owned(),
    }
}

#[doc = "The big letter to tap, or the word of the catch, with the prompt over it."]
#[must_use]
fn ask_of(lesson: &Lesson, wrong: bool) -> Vec<Line> {
    let tint = if wrong { BAD } else { INK };
    let mut lines = vec![lifted(tinted_of(prompt_of(lesson), 0, ACCENT), PROMPT_HIGH)];
    if lesson.catch_open() {
        lines.extend(word_lines(lesson, tint));
    } else {
        lines.push(big_letter(letter_text(lesson.asks()), 0, tint));
    }
    lines
}

#[doc = "The letter of one key, capitalised, as the text the page draws."]
#[must_use]
fn letter_text(key: game_core::Key) -> String {
    letter_of(key).to_ascii_uppercase().to_string()
}

#[doc = "One big letter, in one of the four places of the catch word, or the middle when alone."]
#[must_use]
fn big_letter(text: String, at: usize, tint: [f32; 4]) -> Line {
    let step = crate::counts::cells_of(at) * BIG * 7.0;
    let across = (SPAN - wide_at("A", BIG)) / 2.0 + step;
    line_of(text, place_of(across, BIG_HIGH), tint).sized(BIG)
}

#[doc = "The four letters of the catch word, the one to tap bright and the others quiet."]
#[must_use]
fn word_lines(lesson: &Lesson, tint: [f32; 4]) -> Vec<Line> {
    let on = lesson.catch.on();
    let tap = lesson.catch.tap;
    let shown = on.letters().into_iter().enumerate();
    shown.map(|(at, key)| word_letter(letter_text(key), (at, tap), tint)).collect()
}

#[doc = "One letter of the catch word, placed by its place in the word and tinted by how far the catch has run."]
#[must_use]
fn word_letter(text: String, place: (usize, usize), tint: [f32; 4]) -> Line {
    let shift = 1.5 * BIG * 7.0;
    let line = big_letter(text, place.0, if place.0 == place.1 { tint } else { DIM });
    Line { across: line.across - shift, ..line }
}

#[doc = "The finger that reaches the key now asked for, in its own colour."]
#[must_use]
fn finger_line(lesson: &Lesson) -> Line {
    let finger = finger_of(lesson.asks());
    lifted(tinted_of(name_of(finger), 0, tint_of(finger)), FINGER_HIGH)
}

#[doc = "The same line, put at another height."]
#[must_use]
fn lifted(line: Line, high: f32) -> Line {
    Line { high, ..line }
}

#[doc = "The line at the foot of the board: the way out, and the lives left while the round runs."]
#[must_use]
fn footer_of(lesson: &Lesson) -> Vec<Line> {
    let mut lines = vec![line_of("ESC MENU", place_of(EDGE, 0.05), DIM)];
    if lesson.stage.playing() {
        let text = format!("LIVES {}", lesson.board.lives);
        let across = SPAN - EDGE - wide_at(&text, crate::text::PIXEL);
        lines.push(line_of(text, place_of(across, 0.05), INK));
    }
    lines
}
