mod board;
pub(crate) mod fight;
mod learn;
mod menu;
mod report;

use crate::canvas::{Canvas, TALL, WIDE, area};
use crate::palette::{HILL, NIGHT};
use game_core::{Game, Scene};
use game_save::Progress;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Feel {
    pub(crate) clock: u32,
    pub(crate) flash: u32,
    pub(crate) shake: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct Shown {
    pub(crate) game: Game,
    pub(crate) feel: Feel,
    pub(crate) progress: Progress,
}

pub(crate) fn draw(shown: &Shown) -> Canvas {
    let mut canvas = Canvas::default();
    scenery(&mut canvas);
    screen(&mut canvas, shown);
    if shown.feel.shake > 0 {
        canvas.shake(if (shown.feel.shake / 40).is_multiple_of(2) { 3.0 } else { -3.0 });
    }
    canvas
}

fn screen(canvas: &mut Canvas, shown: &Shown) {
    match shown.game.scene() {
        Scene::Menu => menu::menu(canvas, shown),
        Scene::Intro(intro) => learn::intro(canvas, intro),
        Scene::Quiz(quiz) => learn::quiz(canvas, quiz),
        Scene::Fight(fight) => fight::fight(canvas, fight, shown.feel),
        Scene::Report(report) => report::report(canvas, report),
    }
}

fn scenery(canvas: &mut Canvas) {
    canvas.rect(area(0.0, 0.0, (WIDE, TALL)), NIGHT);
    let hills = [(0.0, 150.0, 70.0), (50.0, 142.0, 60.0), (150.0, 154.0, 90.0)];
    for (x, y, wide) in hills.into_iter().chain([(230.0, 140.0, 90.0)]) {
        canvas.rect(area(x, y, (wide, TALL - y)), HILL);
    }
}
