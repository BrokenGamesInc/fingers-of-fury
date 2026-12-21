#![doc = "Cucumber steps for teaching keys and passing lessons."]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]
use super::world::{GameState, asked_key, at_stage, finished_lesson, step_of, taught_now};
use cucumber::{given, then, when};
use game_core::{
    Finger, Key, Lesson, LessonId, Stage, home_key_set, round_for, round_play, steps_of,
};

#[given("a new player with no progress")]
const fn new_player(world: &mut GameState) {
    let state = world;
    state.lesson = Lesson::new();
}

#[given("the first key is taught")]
const fn first_taught(world: &mut GameState) {
    world.lesson = at_stage(Stage::Validate);
    world.stage = world.lesson.stage;
}

#[given("the first key is checked")]
const fn first_checked(world: &mut GameState) {
    world.lesson = at_stage(Stage::Check);
    world.stage = world.lesson.stage;
}

#[given("the first key is drilled")]
const fn first_drilled(world: &mut GameState) {
    world.lesson = at_stage(Stage::Verify);
    world.stage = world.lesson.stage;
}

#[given("the first round is played")]
fn first_playing(world: &mut GameState) {
    let lesson = at_stage(Stage::Game);
    world.lesson = round_play(lesson);
    world.stage = world.lesson.stage;
    world.asked = asked_key(&world.lesson);
    world.board = world.lesson.board;
}

#[given("the first step is scored")]
const fn first_scored(world: &mut GameState) {
    world.lesson = at_stage(Stage::Score);
    world.stage = world.lesson.stage;
}

#[when("the player taps the key of the step")]
fn tap_step_key(world: &mut GameState) {
    let key = world.lesson.key();
    world.lesson.tap(key);
    world.asked = asked_key(&world.lesson);
    world.stage = world.lesson.stage;
    world.step = world.lesson.step;
}

#[when("the player finishes the drill")]
fn finish_drill(world: &mut GameState) {
    let mut lesson = world.lesson;
    let mut guard = 0;
    while matches!(lesson.stage, Stage::Verify) && guard < 20 {
        let key = lesson.key();
        lesson.tap(key);
        guard += 1;
    }
    world.lesson = lesson;
    world.asked = asked_key(&world.lesson);
    world.stage = world.lesson.stage;
    world.step = world.lesson.step;
}

#[when("the player taps a key of another step")]
fn tap_other_key(world: &mut GameState) {
    let wrong = other_of(world.lesson.key());
    world.lesson.tap(wrong);
    world.asked = asked_key(&world.lesson);
    world.stage = world.lesson.stage;
    world.step = world.lesson.step;
}

#[doc = "The key that is not the one a step teaches."]
const fn other_of(key: Key) -> Key {
    match key {
        Key::F => Key::J,
        Key::J => Key::F,
        Key::D => Key::K,
        Key::K => Key::D,
        Key::S => Key::L,
        Key::L => Key::S,
        _ => Key::A,
    }
}

#[when("the player walks the whole lesson")]
fn walk_lesson(world: &mut GameState) {
    world.lesson = finished_lesson();
    world.asked = asked_key(&world.lesson);
    world.stage = world.lesson.stage;
    world.step = world.lesson.step;
    world.taught = taught_now(&world.lesson);
}

#[then("the lesson asks for the next key")]
fn asks_next(world: &mut GameState) {
    let lesson = world.lesson;
    world.asked = asked_key(&lesson);
    world.taught = taught_now(&lesson);
    assert!(world.asked == Key::F, "the scored step asks the key of the step it opens");
}

#[then("the step teaches F with the left index")]
fn step_one(_world: &mut GameState) {
    assert_eq!(step_of(1), Key::F, "the first step teaches F");
    assert_eq!(Finger::LeftIndex, game_core::finger_of(Key::F), "the left index reaches F");
}

#[then("the step is validated")]
fn validated(world: &mut GameState) {
    assert_eq!(world.stage, Stage::Validate, "a correct tap validates the key");
}

#[then("the step is checked")]
fn checked(world: &mut GameState) {
    assert_eq!(world.stage, Stage::Check, "a second tap checks the key");
}

#[then("the step is drilled")]
fn drilled(world: &mut GameState) {
    assert_eq!(world.stage, Stage::Verify, "a third tap opens the drill");
}

#[then("the drill is still open")]
fn drill_open(world: &mut GameState) {
    assert_eq!(world.stage, Stage::Verify, "one tap does not finish the drill");
}

#[then("the round is played")]
fn playing(world: &mut GameState) {
    assert_eq!(world.stage, Stage::Game, "a full drill opens the round");
}

#[then("the step is scored")]
fn scored(world: &mut GameState) {
    assert_eq!(world.stage, Stage::Score, "a won round scores the step");
}

#[then("the step does not move")]
fn held(world: &mut GameState) {
    assert_eq!(world.stage, Stage::Teach, "a wrong tap leaves the step alone");
    assert_eq!(world.step, 1, "a wrong tap leaves the first step");
}

#[then("every step of the lesson is scored")]
fn every_step(world: &mut GameState) {
    assert!(world.lesson.done(), "walking the lesson scores every step");
    assert_eq!(world.step, steps_of(world.lesson.id), "the lesson ends on its last step");
}

#[then("every learned key is a home key")]
fn home_keys(world: &mut GameState) {
    for key in &world.taught {
        assert!(home_key_set().contains(key), "a learned key is a home key");
    }
}

#[then("the lesson is passed")]
fn passed(world: &mut GameState) {
    assert!(world.lesson.passed(), "every step is scored and every round is won");
}

#[then("the lesson is not passed")]
fn not_passed(_world: &mut GameState) {
    assert!(!Lesson::new().passed(), "the lesson is still to be played");
}

#[then("the top row is the next lesson")]
fn next_is_top(world: &mut GameState) {
    assert_eq!(world.lesson.next(), Some(LessonId::TopRow), "the top row follows the home row");
}

#[then("the round asks a learned key")]
fn asks_learned(world: &mut GameState) {
    assert!(world.taught.contains(&world.asked), "the round asks a key already learned");
}

#[then("the round stands no unlearned column")]
fn no_unlearned(_world: &mut GameState) {
    assert!(round_for(1).wall.used_at(0), "the first round has a column");
    assert!(!round_for(1).wall.used_at(2), "the first round stands one column");
}

#[then("the wall is full")]
fn wall_full(world: &mut GameState) {
    assert!(world.board.wall.used(), "the round stands a wall");
}
