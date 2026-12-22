#![doc = "Tests for the built in bot that plays a lesson with no player."]

use crate::breaker::{steps_left, steps_right};
use crate::keys::steps_of;
use crate::round::round_for;
use crate::{
    Board, Bot, FIRST, GUARD, HOME_KEYS, Key, LAST, Lesson, LessonId, Stage, bot_board, bot_key,
    bot_play,
};

#[doc = "The three rows the game teaches, in the order a player meets them."]
const ROWS: [LessonId; 3] = [LessonId::HomeKeys, LessonId::TopRow, LessonId::Last];

#[doc = "A fresh lesson on one row, on one step."]
fn on(id: LessonId, step: usize) -> Lesson {
    Lesson { id, step, ..Lesson::new() }
}

#[doc = "A lesson with its round open on the given board."]
fn played(lesson: Lesson, board: Board) -> Lesson {
    Lesson { stage: Stage::Game, board, ..lesson }
}

#[doc = "The key that steps the paddle toward the ball, or away from it."]
#[must_use]
fn toward(lesson: &Lesson) -> fn(Key) -> bool {
    if lesson.board.paddle < lesson.board.ball.column { steps_right } else { steps_left }
}

#[doc = "The byte the key the bot taps would send on a console."]
fn tapped(bot: &Bot) -> String {
    format!("{} taps, step {}", bot.taps, bot.lesson.step)
}

#[doc = "Every key the bot taps over a whole lesson, and the steps it walks through."]
fn walked(id: LessonId) -> (Vec<Key>, Vec<usize>) {
    let mut lesson = on(id, FIRST);
    let (mut keys, mut steps) = (Vec::new(), Vec::new());
    let mut guard = 0;
    while !lesson.done() && guard < GUARD {
        let key = bot_key(&lesson);
        if !keys.contains(&key) {
            keys.push(key);
        }
        if !steps.contains(&lesson.step) {
            steps.push(lesson.step);
        }
        lesson.tap(key);
        guard += 1;
    }
    (keys, steps)
}

#[test]
fn the_bot_of_a_first_step_taps_the_key_it_teaches() {
    assert_eq!(bot_key(&Lesson::new()), Key::F, "the first step teaches F, so the bot taps F");
    assert!(HOME_KEYS.contains(&bot_key(&Lesson::new())), "the first tap is a home key");
}

#[test]
fn the_bot_of_a_round_taps_a_key_that_steps_the_paddle() {
    let key = bot_key(&played(on(LessonId::HomeKeys, FIRST), round_for(FIRST)));
    assert_eq!(key, Key::F, "the paddle starts right of the ball, so the bot taps a left key");
}

#[test]
fn the_bot_of_a_round_never_taps_a_key_that_steps_away() {
    for id in ROWS {
        for step in [FIRST, 4, LAST] {
            let played = played(on(id, step), round_for(step));
            let key = bot_key(&played);
            let want = toward(&played);
            assert!(want(key), "the bot of {id:?} step {step} steps toward the ball with {key:?}");
        }
    }
}

#[test]
fn the_bot_of_a_closing_gap_taps_the_key_it_teaches() {
    let mut board = round_for(5);
    board.ball.column = board.paddle;
    let lesson = played(on(LessonId::TopRow, 5), board);
    assert_eq!(bot_key(&lesson), Key::W, "a paddle under the ball taps its own key");
}

#[test]
fn the_bot_of_a_catch_taps_the_letter_it_asks() {
    let lesson = Lesson { step: LAST, ..Lesson::new() };
    let ask = lesson.catch.asks();
    assert_eq!(bot_key(&lesson), ask, "the catch waits for a letter, so the bot taps it");
}

#[doc = "Clears the round of one step with the bot, up to the guard."]
fn cleared(step: usize, id: LessonId) -> bool {
    let mut lesson = on(id, step);
    let mut guard = 0;
    while !lesson.board.won() && !lesson.board.lost() && guard < GUARD {
        lesson.tap(bot_key(&lesson));
        guard += 1;
    }
    lesson.board.won()
}

#[test]
fn the_bot_of_each_round_clears_the_wall() {
    for id in ROWS {
        for step in [FIRST, 4, steps_of(id) - 1] {
            assert!(cleared(step, id), "the bot of {id:?} clears the round of step {step}");
        }
    }
}

#[test]
fn the_bot_of_each_lesson_walks_every_step() {
    for id in ROWS {
        let (_, steps) = walked(id);
        assert_eq!(steps.len(), steps_of(id), "the bot of {id:?} reaches every one of its steps");
    }
}

#[test]
fn the_bot_of_each_lesson_finishes_inside_the_guard() {
    for id in ROWS {
        let bot = bot_play(on(id, FIRST));
        assert!(bot.done(), "the bot of {id:?} plays its lesson to the end");
        assert!(bot.passed(), "the bot of {id:?} wins every round and catch it opens");
        assert!(bot.taps < GUARD, "the bot of {id:?} finishes well inside the guard");
    }
}

#[test]
fn the_bot_walks_every_stage_of_a_step() {
    let mut lesson = Lesson::new();
    let mut seen = Vec::new();
    let mut guard = 0;
    while !lesson.done() && guard < GUARD {
        if !seen.contains(&lesson.stage) {
            seen.push(lesson.stage);
        }
        lesson.tap(bot_key(&lesson));
        guard += 1;
    }
    assert_eq!(seen.len(), 6, "the bot walks teach, validate, check, drill, game and score");
}

#[test]
fn the_same_lesson_plays_the_same_way() {
    assert_eq!(
        bot_play(Lesson::new()).taps,
        bot_play(Lesson::new()).taps,
        "the bot is deterministic"
    );
}

#[test]
fn the_bot_of_a_done_lesson_stays_done() {
    let lesson = Lesson { stage: Stage::Done, ..Lesson::new() };
    assert!(bot_play(lesson).done(), "a finished lesson needs no taps");
}

#[test]
fn the_report_of_a_bot_names_the_step_it_reached() {
    assert!(tapped(&bot_play(Lesson::new())).contains("step"), "the report names the step");
}

#[test]
fn a_round_of_the_first_step_holds_one_column() {
    let board = bot_board(1);
    assert_eq!(board.wall.0.iter().filter(|column| column.used()).count(), 1, "one column stands");
    assert_eq!(
        (board.paddle - board.ball.column).abs(),
        1,
        "the paddle starts one column from the ball, so a key lands on it"
    );
}

#[test]
fn a_round_of_the_last_step_holds_every_column() {
    let board = bot_board(LAST);
    assert_eq!(
        board.wall.0.iter().filter(|column| column.used()).count(),
        7,
        "every column stands"
    );
}
