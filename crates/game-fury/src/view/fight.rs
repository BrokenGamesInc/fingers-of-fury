use super::Feel;
use super::{arena, blows, cards, foes, hud};
use crate::canvas::{Canvas, TALL, WIDE, area};
use crate::palette::BAD;
use game_core::{Card, Fight, Side};

pub(super) const GROUND: f32 = 138.0;
pub(super) const MIDDLE: f32 = 160.0;
const REACH: f32 = 18.0;
const SPAN: f32 = 128.0;

pub(super) fn x_of(side: Side, closeness: u32) -> f32 {
    let near = crate::canvas::part(closeness, 1000);
    let away = (1.0 - near).mul_add(SPAN, REACH);
    match side {
        Side::Left => MIDDLE - away,
        Side::Right => MIDDLE + away,
    }
}

pub(super) fn fight(canvas: &mut Canvas, fight: &Fight, feel: Feel) {
    arena::arena(canvas, fight.keys_lesson());
    action(canvas, fight);
    hud::hud(canvas, fight, feel);
    cards::card(canvas, fight);
    edges(canvas, feel);
}

fn action(canvas: &mut Canvas, fight: &Fight) {
    blows::effects(canvas, fight);
    foes::foes(canvas, fight);
    if !matches!(fight.card, Some((Card::Stage, _))) {
        blows::hero(canvas, fight);
    }
}

fn edges(canvas: &mut Canvas, feel: Feel) {
    if feel.flash > 0 {
        canvas.rect(area(0.0, 0.0, (WIDE, 3.0)), BAD);
        canvas.rect(area(0.0, TALL - 3.0, (WIDE, 3.0)), BAD);
    }
}
