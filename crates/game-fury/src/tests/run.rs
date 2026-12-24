use super::{quads, shown, type_one};
use crate::view::{Shown, draw};
use game_core::{Fight, Key, Kind, Scene};

const MONK_ROBE: [f32; 4] = [0.9, 0.52, 0.2, 1.0];
const NINJA_ROBE: [f32; 4] = [0.28, 0.34, 0.55, 1.0];

fn fight(shown: &Shown) -> Option<&Fight> {
    let Scene::Fight(fight) = shown.game.scene() else { return None };
    Some(fight)
}

fn dots(shown: &Shown, robe: [f32; 4]) -> Vec<f32> {
    let same = |colour: [f32; 4]| colour.map(f32::to_bits) == robe.map(f32::to_bits);
    let held = draw(shown).quads.into_iter().filter(|(_, colour)| same(*colour));
    held.map(|(at, _)| at.wide).collect()
}

fn fell_and_left(shown: &Shown) -> bool {
    let left = |fight: &Fight| {
        fight.wave == 0 && fight.blows.iter().any(|blow| blow.down && blow.kind == Kind::Boss)
    };
    fight(shown).is_none_or(left)
}

#[test]
fn a_beaten_boss_keeps_its_looks_when_the_next_world_opens() {
    let mut shown = shown(5);
    shown.game.press(Key::Tab);
    for frame in 1.. {
        if fell_and_left(&shown) {
            break;
        }
        if frame % 10 == 0 {
            type_one(&mut shown, 1);
        }
        shown.advance(20);
    }
    assert_eq!(fight(&shown).map(Fight::keys_lesson), Some(5));
    let robe = dots(&shown, MONK_ROBE);
    assert!(!robe.is_empty() && robe.iter().all(|wide| *wide > 2.5), "{robe:?}");
    assert!(dots(&shown, NINJA_ROBE).is_empty(), "the next boss fell instead");
}

#[test]
fn a_window_left_alone_stops_the_run_and_goes_on_after() {
    let mut shown = shown(1);
    shown.game.press(Key::Tab);
    shown.feel.away = true;
    for _ in 0..3000 {
        assert_eq!(shown.advance(50), None);
    }
    assert!(fight(&shown).is_some_and(|fight| fight.card.is_some() && fight.record.lives == 3));
    shown.feel.away = false;
    for _ in 0..3000 {
        shown.advance(50);
    }
    assert!(fight(&shown).is_none(), "the run never went on");
}

#[test]
fn the_report_asks_for_space_only_once_it_listens() {
    let mut shown = shown(1);
    shown.game.press(Key::Tab);
    while fight(&shown).is_some() {
        shown.advance(50);
    }
    shown.feel.shake = 0;
    let fresh = quads(&shown);
    shown.advance(1000);
    for _ in 0..20 {
        shown.advance(50);
    }
    assert!(quads(&shown) > fresh, "nothing asks for space");
}

#[test]
fn a_save_that_fails_is_told_and_tried_again_on_the_way_out() {
    let folder = std::env::temp_dir().join(format!("finger-unsaved-{}", std::process::id()));
    std::fs::write(&folder, "a file where the folder should be").unwrap();
    let (path, mut shown) = (folder.join("save.txt"), shown(1));
    shown.game.press(Key::Escape);
    let plain = quads(&shown);
    shown.save(&path);
    assert!(shown.unsaved && quads(&shown) > plain, "the failure is not told");
    shown.bank();
    shown.store(&path);
    assert!(shown.unsaved, "the second failure was forgotten");
    std::fs::remove_file(&folder).unwrap();
    shown.store(&path);
    assert!(!shown.unsaved && game_save::read(&path).unwrap() == shown.progress);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_new_start_puts_the_old_save_aside_and_never_over_an_older_one() {
    let folder = std::env::temp_dir().join(format!("finger-renew-{}", std::process::id()));
    let (path, mut shown) = (folder.join("save.txt"), shown(1));
    for best in [90, 70] {
        shown.progress.record((0, best));
        shown.save(&path);
        assert!(shown.renew(&path) && !path.exists());
        assert_eq!(shown.progress.best_of(0), 0);
    }
    let kept = |number: u32| game_save::read(&folder.join(format!("save-old-{number}.txt")));
    assert_eq!([1, 2].map(|number| kept(number).unwrap().best_of(0)), [90, 70]);
    std::fs::remove_dir_all(&folder).unwrap();
    std::fs::write(&folder, "a file where the folder should be").unwrap();
    shown.progress.record((0, 50));
    shown.unsaved = true;
    assert!(!shown.renew(&path) && shown.progress.best_of(0) == 50, "progress was thrown away");
    std::fs::remove_file(&folder).unwrap();
}
