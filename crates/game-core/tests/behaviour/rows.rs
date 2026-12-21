#![doc = "Cucumber steps for the lessons of the top and bottom rows."]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]
use super::world::{GameState, first_step_of, fresh_on, key_on, step_count, taught_on, walk};
use cucumber::{given, then, when};
use game_core::{Finger, Key, LessonId, finger_of};

#[given("the top row lesson is open")]
const fn open_the_top_row(world: &mut GameState) {
    world.lesson = fresh_on(LessonId::TopRow);
}

#[given("the last lesson is open")]
const fn open_the_last_lesson(world: &mut GameState) {
    world.lesson = fresh_on(LessonId::Last);
}

#[then("the first step of the home row teaches F")]
fn the_home_row_opens_on_f(world: &mut GameState) {
    opens_on(&world.lesson, LessonId::HomeKeys, Key::F, Finger::LeftIndex);
}

#[then("the first step of the top row teaches Q")]
fn the_top_row_opens_on_q(world: &mut GameState) {
    opens_on(&world.lesson, LessonId::TopRow, Key::Q, Finger::LeftPinky);
}

#[then("the first step of the last row teaches Z")]
fn the_bottom_row_opens_on_z(world: &mut GameState) {
    opens_on(&world.lesson, LessonId::Last, Key::Z, Finger::LeftPinky);
}

#[doc = "The first step of one row teaches one key with one finger."]
fn opens_on(lesson: &game_core::Lesson, id: LessonId, key: Key, finger: Finger) {
    assert_eq!(id, lesson.id, "the lesson under test is the row named");
    assert_eq!(lesson.step, first_step_of(), "a fresh lesson opens on its first step");
    assert_eq!(key_on(id, 1), key, "the first step teaches {key:?}");
    assert_eq!(finger_of(key), finger, "the {finger:?} reaches {key:?}");
}

#[then("the lesson is scored on its last step")]
fn scored_on_the_last_step(world: &mut GameState) {
    assert!(world.lesson.done(), "walking the lesson scores every step");
    assert_eq!(world.step, step_count(&world.lesson), "the lesson ends on its last step");
}

#[when("the player walks the lesson they are on")]
fn walk_the_lesson(world: &mut GameState) {
    world.lesson = walk(&world.lesson);
    world.step = world.lesson.step;
    world.taught = taught_on(&world.lesson);
}

#[then("every learned key sits on the row it teaches")]
fn every_key_sits_on_its_row(world: &mut GameState) {
    for key in &world.taught {
        assert!(world.lesson.learns(*key), "the learned {key:?} sits on the row taught");
    }
}
