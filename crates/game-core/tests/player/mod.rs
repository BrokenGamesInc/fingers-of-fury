use game_core::{Fight, Game, Key, Report, Scene};

const FRAME_MS: u32 = 20;
const FRAMES: u32 = 90_000;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Skill {
    pub(crate) reaction: u32,
    pub(crate) slip: u32,
    pub(crate) patient: bool,
}

fn tap(game: &mut Game, key: u8) {
    game.press(Key::Letter(key));
    game.release(Key::Letter(key));
}

pub(crate) fn intro(game: &mut Game) {
    game.press(Key::Letter(b'F'));
    game.press(Key::Letter(b'J'));
    while let Scene::Intro(held) = game.scene() {
        let key = held.key().unwrap_or(b'F');
        tap(game, key);
    }
}

pub(crate) const fn prompt(game: &Game) -> Option<u8> {
    let Scene::Quiz(quiz) = game.scene() else { return None };
    Some(quiz.wanted)
}

pub(crate) fn answer(game: &mut Game) {
    while let Some(key) = prompt(game) {
        tap(game, key);
    }
}

fn aim(game: &Game, patient: bool) -> Option<u8> {
    let Scene::Fight(fight) = game.scene() else { return None };
    let foe = fight.nearest()?;
    let wait = patient && fight.foes.len() < 3 && foe.closeness() < 750;
    foe.wants().filter(|_| !wait)
}

fn strike(game: &mut Game, skill: Skill, count: &mut u32) {
    let Some(key) = aim(game, skill.patient) else { return };
    *count += 1;
    let slipped = skill.slip > 0 && count.is_multiple_of(skill.slip);
    tap(game, if slipped { b'Q' } else { key });
}

pub(crate) fn play(game: &mut Game, skill: Skill, mut seen: impl FnMut(&Fight)) -> Option<Report> {
    let (mut wait, mut count) = (0, 0);
    for _ in 0..FRAMES {
        match game.scene() {
            Scene::Report(report) => return Some(report.clone()),
            Scene::Fight(fight) => seen(fight),
            _ => {}
        }
        wait += FRAME_MS;
        if wait >= skill.reaction {
            wait = 0;
            strike(game, skill, &mut count);
        }
        game.tick(FRAME_MS);
    }
    None
}

pub(crate) fn fight_out(game: &mut Game, skill: Skill) -> Option<Report> {
    play(game, skill, |_| {})
}
