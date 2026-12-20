#![doc = "Tests for the word catch mini game."]

use super::*;

#[doc = "A fresh catch on the home row."]
fn home() -> Catch {
    Catch::of(LessonId::HomeKeys)
}

#[doc = "A fresh catch on the top row."]
fn top() -> Catch {
    Catch::of(LessonId::TopRow)
}

#[doc = "A fresh catch on the bottom row."]
fn bottom() -> Catch {
    Catch::of(LessonId::Last)
}

#[doc = "How many taps the catch allows before it is over."]
fn reach() -> usize {
    rows()
}

#[doc = "The word the catch is on."]
fn on(play: &Catch) -> Word {
    play.on()
}

#[test]
fn the_catch_knows_a_word_for_every_lesson_it_serves() {
    assert_eq!(home().words().len(), 4, "the catch knows four words");
    for word in home().words() {
        assert!(word.keeps_to(), "a word stays on the row it names");
    }
}

#[test]
fn every_word_holds_its_own_letters_on_the_row_it_names() {
    for word in home().words() {
        assert!(word.keeps_to(), "every letter of a word sits on its row");
        assert_eq!(word.taps(), CATCH, "a word asks four letters");
    }
}

#[test]
fn a_word_asks_its_letters_in_the_order_it_writes_them() {
    let word = home().words()[0];
    for tap in 0..CATCH {
        assert!(word.asks_at(tap).is_some(), "the word asks a letter at every tap");
    }
    assert!(word.asks_at(CATCH).is_none(), "the word asks nothing past its last letter");
}

#[test]
fn the_catch_starts_on_the_first_word() {
    assert_eq!(on(&home()), home().words()[0], "the catch opens on the first word");
    assert_eq!(home().tap_of(), 0, "the catch has taken no letter yet");
}

#[test]
fn the_catch_asks_a_letter_and_scores_a_right_one() {
    let play = home();
    let scored = play.tap(play.asks());
    assert_eq!(scored.caught, 1, "a right letter is caught");
    assert_eq!(scored.missed, 0, "a right letter is not a miss");
    assert_eq!(scored.tap_of(), 1, "the catch has come one letter on");
}

#[test]
fn a_wrong_letter_scores_nothing_and_counts_a_miss() {
    let play = home();
    let scored = play.tap(Key::Z);
    assert_eq!(scored.caught, 0, "a wrong letter catches nothing");
    assert_eq!(scored.missed, 1, "the miss is counted");
}

#[test]
fn a_word_ends_once_its_letters_are_asked() {
    let mut scored = home();
    for _ in 0..CATCH {
        scored = scored.tap(scored.asks());
    }
    assert_eq!(scored.word, 1, "the catch moves to the next word");
    assert_eq!(scored.tap, 0, "the letters of the new word start again");
}

#[test]
fn the_letters_come_in_the_order_their_words_write_them() {
    let mut scored = home();
    let mut guard = 0;
    while !scored.over() && guard < reach() {
        scored = scored.tap(scored.asks());
        guard += 1;
    }
    assert!(scored.over(), "the catch ends inside the guard");
    assert_eq!(scored.caught, home().words().len() * CATCH, "every letter was caught");
}

#[test]
fn the_catch_passes_when_no_letter_is_missed() {
    let mut scored = home();
    let mut guard = 0;
    while !scored.over() && guard < reach() {
        scored = scored.tap(scored.asks());
        guard += 1;
    }
    assert!(scored.passed(), "the catch is passed with no misses");
}

#[test]
fn a_catch_of_misses_is_not_passed() {
    let mut scored = home();
    let mut guard = 0;
    while !scored.over() && guard < reach() {
        scored = scored.tap(Key::Z);
        guard += 1;
    }
    assert!(scored.over(), "the catch ends once every letter has gone past");
    assert_eq!(scored.missed, home().words().len() * CATCH, "every letter went past");
    assert!(!scored.passed(), "a catch of misses is not passed");
}

#[test]
fn a_catch_never_runs_past_the_letters_of_its_words() {
    let mut scored = home();
    let mut guard = 0;
    while !scored.over() && guard < reach() {
        let want = scored.asks();
        assert!(on(&scored).asks_at(scored.tap).is_some(), "a caught letter stays on its word");
        scored = scored.tap(want);
        guard += 1;
    }
    assert_eq!(scored.word, home().words().len(), "the catch runs through every word");
}

#[test]
fn a_top_row_catch_asks_only_top_row_keys() {
    let mut scored = top();
    let mut guard = 0;
    while !scored.over() && guard < reach() {
        let asked = scored.asks();
        assert!(TOP_KEYS.contains(&asked), "the top row catch asks {asked:?}");
        scored = scored.tap(scored.asks());
        guard += 1;
    }
    assert!(scored.passed(), "the top row catch is caught clean");
}

#[test]
fn a_bottom_row_catch_asks_only_bottom_row_keys() {
    let mut scored = bottom();
    let mut guard = 0;
    while !scored.over() && guard < reach() {
        let asked = scored.asks();
        assert!(BOTTOM_KEYS.contains(&asked), "the bottom row catch asks {asked:?}");
        scored = scored.tap(scored.asks());
        guard += 1;
    }
    assert!(scored.passed(), "the bottom row catch is caught clean");
}

#[test]
fn the_three_catches_ask_different_letters() {
    assert_ne!(home().asks(), top().asks(), "the top row catch opens on another key");
    assert_ne!(top().asks(), bottom().asks(), "the bottom row catch opens on another key");
}
