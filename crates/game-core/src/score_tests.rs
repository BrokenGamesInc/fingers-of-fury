use super::*;

#[test]
fn a_fresh_run_scores_nothing() {
    let run = Run::new();
    assert_eq!(run.correct, 0, "a fresh run has no correct taps");
    assert_eq!(run.missed, 0, "a fresh run has no misses");
}

#[test]
fn a_correct_tap_raises_the_score() {
    let run = Run::new().hit();
    assert_eq!(run.correct, 1, "one correct tap");
    assert_eq!(run.score(), 1, "one correct tap scores one");
}

#[test]
fn a_wrong_tap_raises_the_miss_count() {
    let run = Run::new().miss();
    assert_eq!(run.missed, 1, "one wrong tap");
    assert_eq!(run.correct, 0, "a wrong tap is not correct");
}

#[test]
fn accuracy_of_a_clean_run_is_full() {
    let mut run = Run::new();
    for _ in 0..20 {
        run = run.hit();
    }
    assert_eq!(run.accuracy(), 100, "20 correct of 20 is 100 percent");
}

#[test]
fn accuracy_of_a_half_clean_run_is_half() {
    let mut run = Run::new();
    for _ in 0..10 {
        run = run.hit();
    }
    for _ in 0..10 {
        run = run.miss();
    }
    assert_eq!(run.accuracy(), 50, "10 correct of 20 is 50 percent");
}

#[test]
fn accuracy_of_an_empty_run_is_zero_not_a_division_by_zero() {
    assert_eq!(Run::new().accuracy(), 0, "no taps means no accuracy");
}

#[test]
fn a_streak_breaks_on_a_miss() {
    let mut run = Run::new();
    for _ in 0..5 {
        run = run.hit();
    }
    run = run.miss();
    for _ in 0..3 {
        run = run.hit();
    }
    assert_eq!(run.best_streak(), 5, "the longer unbroken run of correct taps wins");
}

#[test]
fn a_streak_survives_to_the_end() {
    let mut run = Run::new();
    for _ in 0..7 {
        run = run.hit();
    }
    assert_eq!(run.best_streak(), 7, "seven correct taps in a row");
}

#[test]
fn a_run_of_only_misses_has_no_streak() {
    let mut run = Run::new();
    for _ in 0..4 {
        run = run.miss();
    }
    assert_eq!(run.best_streak(), 0, "no correct tap means no streak");
}

#[test]
fn rate_needs_a_clock_and_reads_in_taps_per_minute() {
    let mut run = Run::new();
    for _ in 0..10 {
        run = run.hit();
    }
    assert_eq!(run.rate(30), 20, "10 correct taps in 30 seconds is 20 per minute");
}

#[test]
fn a_rate_over_no_time_is_zero() {
    assert_eq!(Run::new().rate(0), 0, "no elapsed time means no rate");
}
