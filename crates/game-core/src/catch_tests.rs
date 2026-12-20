#![doc = "Tests for the word catch mini game."]

use super::*;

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
    assert_eq!(words().len(), 4, "the catch knows four words");
    for word in words() {
        assert!(word.keeps_to(), "a word stays on the row it names");
    }
}

#[test]
fn every_word_holds_its_own_letters_on_the_row_it_names() {
    for word in words() {
        assert!(word.keeps_to(), "every letter of a word sits on its row");
        assert_eq!(word.taps(), CATCH, "a word asks four letters");
    }
}

#[test]
fn a_word_asks_its_letters_in_the_order_it_writes_them() {
    let word = words()[0];
    for tap in 0..CATCH {
        assert!(word.asks_at(tap).is_some(), "the word asks a letter at every tap");
    }
    assert!(word.asks_at(CATCH).is_none(), "the word asks nothing past its last letter");
}

#[test]
fn the_catch_starts_on_the_first_word() {
    assert_eq!(on(&Catch::new()), words()[0], "the catch opens on the first word");
    assert_eq!(Catch::new().tap_of(), 0, "the catch has taken no letter yet");
}

#[test]
fn the_catch_asks_a_letter_and_scores_a_right_one() {
    let play = Catch::new();
    let scored = play.tap(play.asks());
    assert_eq!(scored.caught, 1, "a right letter is caught");
    assert_eq!(scored.missed, 0, "a right letter is not a miss");
    assert_eq!(scored.tap_of(), 1, "the catch has come one letter on");
}

#[test]
fn a_wrong_letter_scores_nothing_and_counts_a_miss() {
    let play = Catch::new();
    let scored = play.tap(Key::Z);
    assert_eq!(scored.caught, 0, "a wrong letter catches nothing");
    assert_eq!(scored.missed, 1, "the miss is counted");
}

#[test]
fn a_word_ends_once_its_letters_are_asked() {
    let play = Catch::new();
    let mut scored = play;
    for _ in 0..CATCH {
        scored = scored.tap(scored.asks());
    }
    assert_eq!(scored.word, 1, "the catch moves to the next word");
    assert_eq!(scored.tap, 0, "the letters of the new word start again");
}

#[test]
fn the_letters_come_in_the_order_their_words_write_them() {
    let mut scored = Catch::new();
    let mut guard = 0;
    while !scored.over() && guard < reach() {
        scored = scored.tap(scored.asks());
        guard += 1;
    }
    assert!(scored.over(), "the catch ends inside the guard");
    assert_eq!(scored.caught, words().len() * CATCH, "every letter was caught");
}

#[test]
fn the_catch_passes_when_no_letter_is_missed() {
    let mut scored = Catch::new();
    let mut guard = 0;
    while !scored.over() && guard < reach() {
        scored = scored.tap(scored.asks());
        guard += 1;
    }
    assert!(scored.passed(), "the catch is passed with no misses");
}

#[test]
fn a_catch_of_misses_is_not_passed() {
    let mut scored = Catch::new();
    let mut guard = 0;
    while !scored.over() && guard < reach() {
        scored = scored.tap(Key::Z);
        guard += 1;
    }
    assert!(scored.over(), "the catch ends once every letter has gone past");
    assert_eq!(scored.missed, words().len() * CATCH, "every letter went past");
    assert!(!scored.passed(), "a catch of misses is not passed");
}

#[test]
fn a_catch_never_runs_past_the_letters_of_its_words() {
    let mut scored = Catch::new();
    let mut guard = 0;
    while !scored.over() && guard < reach() {
        let want = scored.asks();
        assert!(on(&scored).asks_at(scored.tap).is_some(), "a caught letter stays on its word");
        scored = scored.tap(want);
        guard += 1;
    }
    assert_eq!(scored.word, words().len(), "the catch runs through every word");
}
