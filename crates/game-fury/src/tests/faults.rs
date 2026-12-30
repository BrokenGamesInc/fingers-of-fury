use super::shown;
use crate::view::Feel;
use crate::view::raid::labels;
use crate::view::tags::{placed, rect};
use game_core::{Board, Cabinet, Game, Key, Scene};

#[test]
fn a_bomb_label_keeps_clear_of_the_prompts_already_drawn() {
    for x in [8.0, 90.0, 312.0] {
        let prompt = rect(b"FJ", (x, 80.0));
        let bomb = placed(b"DK", ((x, 80.0), (12.0, -6.0)), &[prompt]);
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
    let folder = std::env::temp_dir().join(format!("finger-leave-{}", std::process::id()));
    let (blocked, open) = (folder.join("blocked"), folder.join("save.txt"));
    std::fs::create_dir_all(&blocked).unwrap();
    shown.unsaved = true;
    assert!(!shown.leave(&blocked), "left without a word");
    assert!(shown.leave(&blocked), "cannot leave at all");
    shown.save(&open);
    shown.save(&blocked);
    assert!(!shown.leave(&blocked), "a later failure went untold");
    std::fs::remove_dir_all(folder).unwrap();
}

#[doc = "A raid under way, typed for by a player who is a little slow."]
fn measured(seed: u64, level: usize) -> (u32, u32) {
    let mut game = Game::new(seed, level);
    while game.cabinet() != Cabinet::Raid {
        game.press(Key::Letter(b'J'));
    }
    game.press(Key::Tab);
    let (mut covered, mut flown) = (0, 0);
    for frame in 0..6000 {
        game.tick(20);
        if let Some(key) = game.wanted().filter(|_| frame % 20 == 0) {
            game.press(Key::Letter(key));
        }
        let Scene::Arcade(arcade) = game.scene() else { continue };
        let Board::Raid(raid) = &arcade.board else { continue };
        let held: Vec<_> = labels(raid).iter().map(|label| rect(label.code, label.at)).collect();
        let flying = raid.bombs.len() + usize::from(raid.lantern.is_some());
        for (at, label) in held.iter().enumerate().skip(held.len() - flying) {
            flown += 1;
            covered += u32::from(held.iter().take(at).any(|other| other.meets(*label)));
        }
    }
    (covered, flown)
}

#[test]
fn the_labels_of_a_raid_in_play_keep_clear_of_each_other() {
    let runs = (1..6).flat_map(|seed| [1, 6, 11, 15].map(|level| measured(seed, level)));
    let (covered, flown) = runs.fold((0, 0), |sum, run| (sum.0 + run.0, sum.1 + run.1));
    eprintln!("MEASURE covered {covered} of {flown}");
    assert!(flown > 1000 && covered == 0, "{covered} of {flown} covered");
}
