#![doc = "The play page: the wall, the keyboard, the key the lesson asks for and the numbers around them."]

use crate::cheer::{cheer_of, combo_of};
use crate::colours::{ACCENT, BAD, DIM, INK};
use crate::drill::warming;
use crate::figures::breaker_of;
use crate::fingers::{name_of, tint_of};
use crate::flash::{frame_of, sparks_of};
use crate::frames::{Page, Res};
use crate::page::{FOOT_HIGH, SPAN, tinted_of};
use crate::shapes::Spot;
use crate::tap::Tap;
use crate::text::{Line, line_of, place_of, wide_at};
use crate::view::{stood, view_of};
use game_core::{Lesson, Stage, finger_of, letter_of};

#[doc = "How many cells one pixel of the big letter is."]
const BIG: f32 = 0.12;

#[doc = "How high the big letter sits above the floor, in cells."]
const BIG_HIGH: f32 = 2.55;

#[doc = "How high the prompt sits above the floor, in cells."]
const PROMPT_HIGH: f32 = 6.1;

#[doc = "How high the name of the finger sits above the floor, in cells."]
const FINGER_HIGH: f32 = 2.15;

#[doc = "How high the header sits above the floor, in cells."]
const HEADER_HIGH: f32 = 6.55;

#[doc = "How far the header and the footer stand in from the edge of the board, in cells."]
const EDGE: f32 = 0.15;

#[doc = "The page of one lesson being played, with the flash and the cheer of its last tap."]
#[must_use]
pub(crate) fn play_page(lesson: &Lesson, tap: Tap) -> Page {
    let (mut shapes, mut lines) = crate::keyboard::caps_of(lesson);
    shapes.extend(board_shapes(lesson, tap));
    lines.extend(words_of(lesson, tap));
    lines.extend(footer_of(lesson));
    Page { res: Res::default(), shapes, lines, touches: Vec::new() }
}

#[doc = "The words of the play page: the header, the combo, the ask and the finger."]
#[must_use]
fn words_of(lesson: &Lesson, tap: Tap) -> Vec<Line> {
    let mut lines = Vec::new();
    lines.extend(header_of(lesson));
    lines.extend(combo_of(lesson));
    lines.extend(ask_of(lesson, tap));
    lines.push(finger_line(lesson));
    lines
}

#[doc = "The boxes of the board, the flash of the last tap and the sparks it threw."]
#[must_use]
fn board_shapes(lesson: &Lesson, tap: Tap) -> Vec<Spot> {
    let mut shapes = breaker_of(&view_of(lesson), wall_stood(lesson));
    shapes.extend(frame_of(tap));
    shapes.extend(sparks_of(lesson, tap));
    shapes
}

#[doc = "The seven columns the wall shows: the drill's own progress while it warms up, else the round's wall."]
#[must_use]
fn wall_stood(lesson: &Lesson) -> [bool; 7] {
    if warming(lesson) { crate::drill::stood_of(lesson) } else { stood(view_of(lesson).wall) }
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
fn ask_of(lesson: &Lesson, tap: Tap) -> Vec<Line> {
    let tint = if tap == Tap::Miss { BAD } else { INK };
    let mut lines = vec![prompt_line(lesson, tap)];
    if lesson.catch_open() {
        lines.extend(word_lines(lesson, tint));
    } else {
        lines.push(big_letter(letter_text(lesson.asks()), 0, tint));
    }
    lines
}

#[doc = "The line under the header: the prompt, or the cheer the last tap earned in its place."]
#[must_use]
fn prompt_line(lesson: &Lesson, tap: Tap) -> Line {
    let word = cheer_of(lesson, tap).unwrap_or_default();
    let text = if word.is_empty() { prompt_of(lesson) } else { word.to_owned() };
    lifted(tinted_of(text, 0, ACCENT), PROMPT_HIGH)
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
    let mut lines = vec![line_of("ESC MENU", place_of(EDGE, FOOT_HIGH), DIM)];
    if lesson.stage.playing() {
        let text = format!("LIVES {}", lesson.board.lives);
        let across = SPAN - EDGE - wide_at(&text, crate::text::PIXEL);
        lines.push(line_of(text, place_of(across, FOOT_HIGH), INK));
    }
    lines
}
