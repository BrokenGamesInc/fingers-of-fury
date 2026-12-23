mod hands;
mod play;
mod screens;

use crate::canvas::{Canvas, TALL, WIDE, area};
use crate::palette::{HILL, NIGHT};
use game_core::{Game, Scene};
use game_save::Progress;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Feel {
    pub(crate) clock: u32,
    pub(crate) flash: u32,
    pub(crate) burst: u32,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Shown {
    pub(crate) game: Game,
    pub(crate) feel: Feel,
    pub(crate) progress: Progress,
}

pub(crate) fn draw(shown: Shown) -> Canvas {
    let mut canvas = Canvas::default();
    scenery(&mut canvas);
    screen(&mut canvas, shown);
    canvas
}

fn screen(canvas: &mut Canvas, shown: Shown) {
    match shown.game.scene() {
        Scene::Title => screens::title(canvas, shown),
        Scene::Hands(hands) => hands::placement(canvas, hands),
        Scene::Play(round) => play::round(canvas, round, shown.feel),
        Scene::Result(score) => screens::result(canvas, score),
    }
}

fn scenery(canvas: &mut Canvas) {
    canvas.rect(area(0.0, 0.0, (WIDE, TALL)), NIGHT);
    let hills = [(0.0, 160.0, 70.0), (50.0, 152.0, 60.0), (150.0, 164.0, 90.0)];
    for (x, y, wide) in hills.into_iter().chain([(230.0, 150.0, 90.0)]) {
        canvas.rect(area(x, y, (wide, TALL - y)), HILL);
    }
}
