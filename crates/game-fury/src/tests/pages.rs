use super::{key_for, quads, shown};
use crate::view::{Feel, Shown};
use game_core::{Cabinet, Game, Habits, Item, Key, Past, STARS, Scene, Trouble, lesson_count};
use game_save::{Progress, decode, encode};

#[doc = "A player with a past, on the main menu: levels beaten, and a slip in so many presses of one key."]
fn returning(beaten: usize) -> Shown {
    let stars = (0..beaten).map(|_| 2).collect();
    let past = Past { stars, learned: vec![1; beaten], ..Past::default() };
    let progress = Progress { stars: past.stars.clone(), ..Progress::default() };
    Shown { game: Game::returning(5, past), feel: Feel::default(), progress, unsaved: false }
}

#[doc = "Fights on, pressing K for every other D and D for every other K."]
fn mixing_up(shown: &mut Shown, presses: u32) {
    let mut count = 0_u32;
    while shown.game.past().habits.ever() < presses {
        let Some(key) = shown.game.wanted() else {
            again(shown);
            continue;
        };
        count += 1;
        let key = match key {
            b'D' if count.is_multiple_of(2) => b'K',
            b'K' if count.is_multiple_of(2) => b'D',
            _ => key,
        };
        shown.game.press(Key::Letter(key));
        (0..12).for_each(|_| {
            shown.advance(20);
        });
    }
}

fn type_right(shown: &mut Shown) {
    if let Some(key) = shown.game.wanted() {
        shown.game.press(key_for(key));
    }
    wait(shown);
}

fn wait(shown: &mut Shown) {
    for _ in 0..12 {
        shown.advance(20);
    }
}

fn to_training(shown: &mut Shown) {
    for key in [Key::Escape, Key::Escape, Key::Move(1), Key::Space] {
        shown.game.press(key);
    }
}

fn again(shown: &mut Shown) {
    match shown.game.scene() {
        Scene::Fight(_) => {
            shown.advance(20);
        }
        Scene::Menu => {
            shown.game.press(Key::Tab);
        }
        _ => {
            shown.game.press(Key::Escape);
        }
    }
}

pub(super) fn mixed_up() -> Shown {
    let mut shown = shown(3);
    mixing_up(&mut shown, 400);
    shown.bank();
    assert_eq!(hardest(&shown), Some(Trouble::Swap(b'D', b'K')));
    shown
}

fn hardest(shown: &Shown) -> Option<Trouble> {
    shown.game.past().habits.findings().first().map(|held| held.trouble)
}

#[test]
fn every_line_of_the_main_menu_draws_and_opens_its_page() {
    let mut shown = returning(3);
    for item in Item::ALL {
        assert!(matches!(shown.game.scene(), Scene::Title(held) if *held == item));
        assert_eq!(shown.game.chosen(Key::Space), Some(item));
        quads(&shown);
        let mut opened = shown.clone();
        opened.game.press(Key::Space);
        quads(&opened);
        let stays = matches!(item, Item::Sound | Item::Screen | Item::Exit);
        assert_eq!(matches!(opened.game.scene(), Scene::Title(_)), stays, "{item:?}");
        shown.game.press(Key::Move(1));
    }
    assert!(matches!(shown.game.scene(), Scene::Title(Item::Go)), "the menu does not go round");
}

#[test]
fn a_new_player_starts_with_the_first_two_keys_and_others_go_on() {
    let mut fresh = returning(0);
    assert!(fresh.game.fresh());
    fresh.game.press(Key::Space);
    assert!(matches!(fresh.game.scene(), Scene::Intro(held) if held.lesson == 0));
    let mut held = returning(3);
    held.game.press(Key::Space);
    assert!(matches!(held.game.scene(), Scene::Intro(intro) if intro.lesson == 3));
}

#[test]
fn every_level_of_every_game_opens_for_a_new_player() {
    for cabinet in Cabinet::ALL {
        for level in 1..=lesson_count() {
            let mut shown = shown(level);
            while shown.game.cabinet() != cabinet {
                shown.game.press(Key::Letter(b'J'));
            }
            quads(&shown);
            shown.game.press(Key::Tab);
            let playing = matches!(shown.game.scene(), Scene::Fight(_) | Scene::Arcade(_));
            assert!(playing, "{cabinet:?} level {level}");
        }
    }
}

#[test]
fn escape_goes_from_a_run_to_the_levels_to_the_main_menu_and_stays() {
    let mut shown = shown(9);
    shown.game.press(Key::Tab);
    shown.game.press(Key::Escape);
    assert!(matches!(shown.game.scene(), Scene::Menu) && shown.game.lesson() == 8);
    for _ in 0..2 {
        shown.game.press(Key::Escape);
        assert!(matches!(shown.game.scene(), Scene::Title(Item::Levels)));
    }
}

#[test]
fn the_training_page_and_all_of_its_practice_draw() {
    let mut shown = mixed_up();
    to_training(&mut shown);
    assert!(matches!(shown.game.scene(), Scene::Coach(_)), "{:?}", shown.game.scene());
    quads(&shown);
    shown.game.press(Key::Space);
    let mut reports = 0;
    while !matches!(shown.game.scene(), Scene::Coach(_)) {
        if matches!(shown.game.scene(), Scene::Report(_)) {
            (0..20).for_each(|_| {
                shown.advance(50);
            });
            quads(&shown);
            reports += 1;
            shown.game.press(Key::Space);
        }
        type_right(&mut shown);
        quads(&shown);
    }
    assert_eq!(reports, 2, "the exercise and the game each have a report");
}

#[test]
fn a_practice_run_saves_habits_but_no_score_and_no_stars() {
    let mut shown = mixed_up();
    let before = shown.progress.clone();
    to_training(&mut shown);
    shown.game.press(Key::Tab);
    while !matches!(shown.game.scene(), Scene::Report(_)) {
        type_right(&mut shown);
    }
    assert!(shown.keep());
    assert_eq!((&shown.progress.best, &shown.progress.stars), (&before.best, &before.stars));
    assert!(shown.progress.habits.first() > before.habits.first());
}

#[test]
fn a_player_comes_back_from_the_save_with_the_same_trouble() {
    let shown = mixed_up();
    let kept = decode(&encode(&shown.progress));
    let past = Past {
        stars: kept.stars,
        learned: kept.learned,
        habits: Habits::of_row(&kept.habits),
        seat: kept.seat,
    };
    assert_eq!(past.habits.findings(), shown.game.past().habits.findings());
    assert_eq!(past.stars, shown.game.past().stars);
}

#[test]
fn a_beaten_level_is_saved_with_its_stars_as_soon_as_its_boss_falls() {
    let mut shown = shown(2);
    shown.game.press(Key::Tab);
    while shown.game.past().stars.is_empty() {
        assert!(!shown.keep(), "the save was written in the middle of a level");
        type_right(&mut shown);
    }
    assert!(shown.keep() && !shown.keep());
    assert_eq!(shown.progress.stars, [0, STARS]);
}
