#![doc = "Tests for the built in bot that plays a lesson with no player."]

use crate::{Bot, HOME_KEYS, LAST, Lesson, Stage, bot_board, bot_key, bot_play};

#[doc = "A fresh lesson."]
const fn fresh() -> Lesson {
    Lesson::new()
}

#[doc = "The byte the key the bot taps would send on a console."]
fn tapped(bot: &Bot) -> String {
    format!("{} taps, step {}", bot.taps, bot.lesson.step)
}

#[test]
fn the_bot_asks_for_the_key_the_lesson_asks() {
    assert_eq!(bot_key(&fresh()), fresh().asked(), "a bot taps what the lesson asks for");
}

#[test]
fn the_bot_never_taps_a_key_the_round_would_ignore() {
    let mut lesson = Lesson::new();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        let key = bot_key(&lesson);
        assert_eq!(key, lesson.asked(), "the bot taps the key the lesson asks for");
        lesson.tap(key);
        guard += 1;
    }
    assert!(lesson.done(), "the bot reaches the end of the lesson");
}

#[test]
fn the_bot_finishes_the_lesson() {
    assert!(bot_play(fresh()).done(), "the bot plays the whole lesson");
}

#[test]
fn the_bot_passes_the_lesson() {
    assert!(bot_play(fresh()).passed(), "the bot wins every round on the way");
}

#[test]
fn the_bot_walks_every_step() {
    let mut lesson = fresh();
    let mut reached = Vec::new();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        if !reached.contains(&lesson.step) {
            reached.push(lesson.step);
        }
        lesson.tap(bot_key(&lesson));
        guard += 1;
    }
    assert_eq!(reached.len(), LAST, "the bot reaches every step of the lesson");
}

#[test]
fn the_bot_walks_every_stage() {
    let mut lesson = fresh();
    let mut seen = Vec::new();
    let mut guard = 0;
    while !lesson.done() && guard < 400 {
        if !seen.contains(&lesson.stage) {
            seen.push(lesson.stage);
        }
        lesson.tap(bot_key(&lesson));
        guard += 1;
    }
    assert_eq!(seen.len(), 6, "the bot walks teach, validate, check, drill, game and score");
}

#[test]
fn the_bot_never_runs_past_the_guard() {
    assert!(bot_play(fresh()).taps < 400, "the bot finishes well inside the guard");
}

#[test]
fn the_same_lesson_plays_the_same_way() {
    assert_eq!(bot_play(fresh()).taps, bot_play(fresh()).taps, "the bot is deterministic");
}

#[test]
fn the_board_of_a_step_is_its_round() {
    assert!(!bot_board(1).won(), "a fresh round has blocks standing");
}

#[test]
fn the_bot_of_a_done_lesson_stays_done() {
    let lesson = Lesson { stage: Stage::Done, ..fresh() };
    assert!(bot_play(lesson).done(), "a finished lesson needs no taps");
}

#[test]
fn the_tapped_report_names_the_step() {
    assert!(tapped(&bot_play(fresh())).contains("step"), "the report names the step it reached");
}

#[test]
fn the_bot_of_the_last_step_is_the_key_of_that_step() {
    let lesson = Lesson { step: LAST, ..fresh() };
    assert_eq!(bot_key(&lesson), lesson.asked(), "the last step asks its own key");
}

#[test]
fn a_round_of_the_first_step_holds_one_column() {
    let board = bot_board(1);
    assert_eq!(board.wall.0.iter().filter(|column| column.used()).count(), 1, "one column stands");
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

#[test]
fn the_bot_of_a_fresh_lesson_taps_a_home_key() {
    assert!(HOME_KEYS.contains(&bot_key(&fresh())), "the first tap is a home key");
}

#[test]
fn a_round_of_the_first_step_starts_the_paddle_beside_the_ball() {
    let board = bot_board(1);
    assert!(
        (board.paddle - board.ball.column).abs() == 1,
        "the paddle starts one column from the ball, so a key lands on it"
    );
}
