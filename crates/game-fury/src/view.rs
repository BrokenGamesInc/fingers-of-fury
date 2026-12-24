mod arcade;
mod arena;
mod blows;
mod board;
mod cards;
mod coach;
mod drill;
mod fight;
pub(crate) mod foes;
mod hud;
mod learn;
mod maze;
mod menu;
mod raid;
mod report;
mod tags;
mod title;
mod wall;

use crate::canvas::{Canvas, TALL, WIDE, area};
use crate::palette::{BAD, HILL, NIGHT};
use crate::text::pen;
use game_core::{Cabinet, Fight, Game, Scene, text};
use game_save::Progress;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Feel {
    pub(crate) clock: u32,
    pub(crate) flash: u32,
    pub(crate) shake: u32,
    pub(crate) best: u32,
    pub(crate) away: bool,
    pub(crate) muted: bool,
    pub(crate) wide: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct Shown {
    pub(crate) game: Game,
    pub(crate) feel: Feel,
    pub(crate) progress: Progress,
    pub(crate) unsaved: bool,
}

pub(crate) fn draw(shown: &Shown) -> Canvas {
    let mut canvas = Canvas::default();
    scenery(&mut canvas);
    screen(&mut canvas, shown);
    warn(&mut canvas, shown);
    if shown.feel.shake > 0 {
        canvas.shake(if (shown.feel.shake / 40).is_multiple_of(2) { 3.0 } else { -3.0 });
    }
    canvas
}

fn screen(canvas: &mut Canvas, shown: &Shown) {
    match shown.game.scene() {
        Scene::Title(item) => title::title(canvas, shown, *item),
        Scene::Menu => menu::menu(canvas, shown),
        Scene::Coach(coach) => coach::coach(canvas, shown, coach),
        Scene::Report(report) => report::report(canvas, report),
        scene => playing(canvas, shown, scene),
    }
}

#[doc = "Tells that the progress could not be saved, on the pages with room for it at the top."]
fn warn(canvas: &mut Canvas, shown: &Shown) {
    let roomy = matches!(shown.game.scene(), Scene::Title(_) | Scene::Renew(_) | Scene::Report(_));
    if shown.unsaved && roomy {
        canvas.centred(text("unsaved"), pen(1.0, BAD).at(0.0, 2.0));
    }
}

fn playing(canvas: &mut Canvas, shown: &Shown, scene: &Scene) {
    match scene {
        Scene::Drill(drill) => drill::drill(canvas, drill),
        Scene::Intro(intro) => learn::intro(canvas, intro),
        Scene::Quiz(quiz) => learn::quiz(canvas, quiz),
        Scene::Fight(fight) => fighting(canvas, shown, fight),
        Scene::Arcade(arcade) => arcade::arcade(canvas, arcade, shown),
        scene => plain(canvas, scene),
    }
}

fn plain(canvas: &mut Canvas, scene: &Scene) {
    match scene {
        Scene::Renew(sure) => title::renew(canvas, *sure),
        Scene::Credits => title::credits(canvas),
        _ => {}
    }
}

fn fighting(canvas: &mut Canvas, shown: &Shown, fight: &Fight) {
    let best = shown.progress.best_of(Cabinet::Fight.slot(fight.lesson));
    fight::fight(canvas, fight, Feel { best, ..shown.feel });
}

fn scenery(canvas: &mut Canvas) {
    canvas.rect(area(0.0, 0.0, (WIDE, TALL)), NIGHT);
    let hills = [(0.0, 150.0, 70.0), (50.0, 142.0, 60.0), (150.0, 154.0, 90.0)];
    for (x, y, wide) in hills.into_iter().chain([(230.0, 140.0, 90.0)]) {
        canvas.rect(area(x, y, (wide, TALL - y)), HILL);
    }
}
