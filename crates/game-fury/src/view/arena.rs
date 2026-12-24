use super::fight::{GROUND, x_of};
use crate::canvas::{Canvas, WIDE, area};
use crate::palette::{Colour, DIM, GOLD};
use game_core::{Side, WORLD};

const SKIES: [Colour; 3] =
    [[0.06, 0.13, 0.12, 1.0], [0.07, 0.07, 0.14, 1.0], [0.2, 0.08, 0.12, 1.0]];
const SHADES: [Colour; 3] =
    [[0.11, 0.25, 0.19, 1.0], [0.14, 0.15, 0.28, 1.0], [0.33, 0.13, 0.17, 1.0]];
const LIGHTS: [Colour; 3] =
    [[0.5, 0.68, 0.45, 1.0], [0.85, 0.86, 0.75, 1.0], [0.95, 0.55, 0.25, 1.0]];

pub(super) fn arena(canvas: &mut Canvas, level: usize) {
    backdrop(canvas, level);
    floor(canvas);
}

pub(super) fn backdrop(canvas: &mut Canvas, level: usize) {
    let place = (level / WORLD).min(SKIES.len() - 1);
    let hour = u8::try_from(level % WORLD).unwrap_or(0);
    let held = |from: [Colour; 3]| from.get(place).copied().unwrap_or(DIM);
    canvas.rect(area(0.0, 0.0, (WIDE, GROUND)), held(SKIES));
    moon(canvas, f32::from(hour).mul_add(8.0, 29.0), held(LIGHTS));
    scenery(canvas, place, held(SHADES));
}

fn moon(canvas: &mut Canvas, x: f32, light: Colour) {
    for (row, half) in (0_u8..).zip([4.0, 6.0, 8.0, 9.0, 9.0, 9.0, 8.0, 6.0, 4.0]) {
        canvas.rect(area(x - half, f32::from(row).mul_add(2.0, 44.0), (half * 2.0, 2.0)), light);
    }
}

fn scenery(canvas: &mut Canvas, place: usize, shade: Colour) {
    match place {
        0 => bamboo(canvas, shade),
        1 => roofs(canvas, shade),
        _ => gate(canvas, shade),
    }
}

fn roofs(canvas: &mut Canvas, shade: Colour) {
    for x in [10.0, 120.0, 250.0] {
        canvas.rect(area(x, 96.0, (60.0, 6.0)), shade);
        canvas.rect(area(x + 10.0, 102.0, (40.0, 36.0)), shade);
    }
}

fn bamboo(canvas: &mut Canvas, shade: Colour) {
    for x in [14.0, 34.0, 76.0, 118.0, 196.0, 240.0, 284.0, 302.0] {
        canvas.rect(area(x, 40.0, (5.0, 98.0)), shade);
        canvas.rect(area(x - 1.0, 78.0, (7.0, 2.0)), shade);
    }
}

fn gate(canvas: &mut Canvas, shade: Colour) {
    canvas.rect(area(70.0, 52.0, (180.0, 8.0)), shade);
    canvas.rect(area(84.0, 70.0, (152.0, 5.0)), shade);
    canvas.rect(area(96.0, 52.0, (10.0, 86.0)), shade);
    canvas.rect(area(214.0, 52.0, (10.0, 86.0)), shade);
}

fn floor(canvas: &mut Canvas) {
    canvas.rect(area(0.0, GROUND, (WIDE, 2.0)), DIM);
    for side in [Side::Left, Side::Right] {
        let (edge, inner) = (x_of(side, 750), x_of(side, 1000));
        let at = area(edge.min(inner), GROUND, ((edge - inner).abs(), 2.0));
        canvas.rect(at, GOLD);
    }
}
