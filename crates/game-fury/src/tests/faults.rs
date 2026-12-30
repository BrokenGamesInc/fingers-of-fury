use super::shown;
use crate::view::Feel;
use crate::view::tags::{placed, rect};

#[test]
fn a_bomb_label_keeps_clear_of_the_prompts_already_drawn() {
    for x in [8.0, 90.0, 312.0] {
        let prompt = rect(b"FJ", (x, 80.0));
        let bomb = placed(b"DK", (x, 80.0), &[prompt]);
        assert!(!rect(b"DK", bomb).meets(prompt), "covered at {x}");
    }
}

#[test]
fn nothing_blinks_in_a_calm_game() {
    let mut feel = Feel { clock: 150, ..Feel::default() };
    assert!(!feel.lit(150));
    feel.quiet.calm = true;
    assert!(feel.lit(150));
}

#[test]
fn the_first_exit_waits_when_the_progress_cannot_be_saved() {
    let mut shown = shown(1);
    let blocked = std::env::temp_dir();
    shown.unsaved = true;
    assert!(!shown.leave(&blocked), "left without a word");
    assert!(shown.leave(&blocked), "cannot leave at all");
}
