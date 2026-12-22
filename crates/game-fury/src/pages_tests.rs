#![doc = "Tests for the menu, levels, options, credits and results pages."]

use crate::frames::Page;
use crate::hud::{credits_page, levels_page, menu_page, options_page, results_page};
use crate::options::Held;
use crate::shapes::cells_of;
use crate::text::{PIXEL, wide_at};
use game_core::{Key, Lesson, LessonId, Stage};
use game_save::Progress;

#[doc = "A save that reached the top row."]
fn on_top() -> Progress {
    Progress { found: true, lesson: LessonId::TopRow, score: 12 }
}

#[doc = "A lesson that ended with every letter caught."]
fn passed() -> Lesson {
    let mut lesson = game_core::on(LessonId::HomeKeys);
    lesson.stage = Stage::Done;
    lesson.catch = game_core::Catch { word: 4, caught: 16, ..lesson.catch };
    lesson
}

#[doc = "Every page of the front end but the play page."]
fn every_page() -> Vec<Page> {
    vec![
        menu_page(Progress::default()),
        menu_page(on_top()),
        levels_page(on_top()),
        options_page(&Held::default()),
        options_page(&Held { size: 1, layout: 1 }),
        credits_page(),
        results_page(&passed()),
        results_page(&Lesson::new()),
    ]
}

#[doc = "Whether the line of one text on a page is drawn in one colour."]
fn drawn_in(page: &Page, text: &str, tint: [f32; 4]) -> bool {
    let same = |one: [f32; 4]| one.iter().zip(tint).all(|(a, b)| a.to_bits() == b.to_bits());
    page.lines.iter().any(|line| line.text == text && same(line.tint))
}

#[doc = "The texts of the lines of a page."]
fn texts(page: &Page) -> Vec<String> {
    page.lines.iter().map(|line| line.text.to_string()).collect()
}

#[test]
fn every_line_of_every_page_sits_inside_the_board() {
    for page in every_page() {
        for line in &page.lines {
            let wide = wide_at(&line.text, line.size);
            assert!(line.across >= 0.0, "{} starts inside the left edge", line.text);
            assert!(line.across + wide <= cells_of(), "{} ends inside the right edge", line.text);
            assert!(line.high >= 0.0, "{} sits above the floor", line.text);
            assert!(
                7.0_f32.mul_add(PIXEL, line.high) <= cells_of(),
                "{} sits under the top",
                line.text
            );
        }
    }
}

#[test]
fn no_two_lines_of_a_page_stand_on_one_spot() {
    for page in every_page() {
        let spots: Vec<(i32, i32)> = page
            .lines
            .iter()
            .filter(|line| line.text.len() > 1)
            .map(|line| (line.high.to_bits().cast_signed(), 0))
            .collect();
        let mut sorted = spots.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(
            sorted.len(),
            spots.len(),
            "two lines of text share one row: {:?}",
            texts(&page)
        );
    }
}

#[test]
fn the_menu_names_a_key_for_each_of_its_six_items() {
    let keys: Vec<Key> =
        menu_page(Progress::default()).touches.iter().map(|(_, key)| *key).collect();
    assert_eq!(
        keys,
        [Key::C, Key::N, Key::L, Key::O, Key::R, Key::X],
        "the menu keys in reading order"
    );
}

#[test]
fn the_menu_shows_a_hint_letter_before_each_item() {
    let shown = texts(&menu_page(Progress::default()));
    for hint in ["C", "N", "L", "O", "R", "X"] {
        assert!(shown.iter().any(|text| text == hint), "the menu shows the hint {hint}");
    }
}

#[test]
fn a_touch_in_the_middle_of_an_item_presses_its_key() {
    let page = menu_page(Progress::default());
    for (spot, key) in &page.touches {
        let (across, high) = (spot.across + spot.wide / 2.0, spot.high + spot.tall / 2.0);
        assert_eq!(page.touched(across, high), Some(*key), "the middle of {key:?} presses {key:?}");
    }
}

#[test]
fn the_touch_boxes_of_a_page_do_not_overlap() {
    let page = menu_page(Progress::default());
    for pair in page.touches.windows(2) {
        let (low, up) = (&pair[0].0, &pair[1].0);
        assert!(up.high + up.tall <= low.high + 1e-4, "the boxes of two items stand apart");
    }
}

#[test]
fn continue_is_dim_until_a_save_is_found() {
    let dim = |best| drawn_in(&menu_page(best), "CONTINUE", crate::colours::DIM);
    assert!(dim(Progress::default()), "no save leaves CONTINUE dim");
    assert!(!dim(on_top()), "a save lights CONTINUE");
}

#[test]
fn the_levels_page_marks_the_levels_a_save_has_passed() {
    let shown = texts(&levels_page(on_top()));
    assert!(shown.contains(&"HOME ROW DONE".to_owned()), "the home row is done: {shown:?}");
    assert!(shown.contains(&"TOP ROW NEXT".to_owned()), "the top row is next: {shown:?}");
    assert!(shown.contains(&"BOTTOM ROW".to_owned()), "the bottom row is not reached: {shown:?}");
}

#[test]
fn the_levels_page_marks_nothing_without_a_save() {
    let shown = texts(&levels_page(Progress::default()));
    assert!(shown.contains(&"HOME ROW".to_owned()), "no save marks no level: {shown:?}");
}

#[test]
fn the_options_page_names_the_window_size_and_the_layout() {
    let shown = texts(&options_page(&Held { size: 1, layout: 1 }));
    assert!(shown.contains(&"WINDOW 1280X720".to_owned()), "the size shows: {shown:?}");
    assert!(shown.contains(&"LAYOUT DVORAK".to_owned()), "the layout shows: {shown:?}");
}

#[test]
fn the_options_page_no_longer_offers_sound_or_music() {
    let shown = texts(&options_page(&Held::default())).join(" ");
    assert!(!shown.contains("SOUND") && !shown.contains("MUSIC"), "no setting without an effect");
}

#[test]
fn a_passed_lesson_offers_the_next_one() {
    let page = results_page(&passed());
    assert!(texts(&page).contains(&"LESSON COMPLETE".to_owned()), "the title says so");
    assert!(drawn_in(&page, "NEXT LESSON", crate::colours::INK), "the next lesson is lit");
}

#[test]
fn a_lesson_that_was_not_passed_says_try_again() {
    let page = results_page(&Lesson::new());
    assert!(texts(&page).contains(&"TRY AGAIN".to_owned()), "the title says so");
    assert!(drawn_in(&page, "NEXT LESSON", crate::colours::DIM), "the next lesson is shut");
}
