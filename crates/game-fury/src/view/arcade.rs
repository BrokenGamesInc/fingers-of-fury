use super::board::named;
use super::cards::{Billing, card, place_name};
use super::hud::{Status, hud};
use super::{Feel, Shown, arena, fight, maze, raid, wall};
use crate::canvas::{Canvas, area, px, whole};
use crate::palette::{BAD, Colour, GOLD, INK};
use crate::text::{pen, width};
use game_core::{Arcade, Board, Burst, Card, Mode, Spark, WORLD, text};

pub(super) fn arcade(canvas: &mut Canvas, arcade: &Arcade, shown: &Shown) {
    let run = &arcade.run;
    let best = shown.progress.best_of(arcade.cabinet.slot(run.lesson));
    let feel = Feel { best, ..shown.feel };
    arena::backdrop(canvas, run.level());
    board(canvas, arcade, feel);
    over(canvas, arcade, feel);
    fight::edges(canvas, feel);
}

fn over(canvas: &mut Canvas, arcade: &Arcade, feel: Feel) {
    let run = &arcade.run;
    run.sparks.iter().for_each(|spark| flash(canvas, *spark));
    let (title, mortal) = (footing(arcade), run.mode == Mode::Real);
    hud(canvas, &Status { record: &run.record, title, mortal }, feel);
    if let Some((kind, _)) = run.card {
        card(canvas, &billing(arcade, kind));
    }
}

#[doc = "The level, or in a practice round the finger for the next key."]
fn footing(arcade: &Arcade) -> String {
    let run = &arcade.run;
    if run.mode == Mode::Real {
        return place_name(run.level(), run.wave);
    }
    let next = arcade.wanted().filter(|_| run.hinted());
    next.map_or_else(|| text("drill").to_owned(), named)
}

fn board(canvas: &mut Canvas, arcade: &Arcade, feel: Feel) {
    match &arcade.board {
        Board::Wall(held) => wall::wall(canvas, held, feel),
        Board::Raid(held) => raid::raid(canvas, held, feel),
        Board::Maze(held) => maze::maze(canvas, held, maze::look(arcade.run.level(), feel)),
    }
}

fn billing(arcade: &Arcade, card: Card) -> Billing {
    let (run, game) = (&arcade.run, arcade.cabinet);
    let name = match card {
        Card::Boss => text(&format!("chief{}", game.number())),
        Card::Stage => text(&format!("world{}", run.level() / WORLD)),
        Card::Wave => text(&format!("game{}", game.number())),
    };
    let (level, wave, bonus, about) = (run.level(), run.wave, run.bonus, run.about());
    Billing { card, level, wave, bonus, name, game, about }
}

const fn colour_of(burst: Burst) -> Colour {
    match burst {
        Burst::Hit => INK,
        Burst::Down | Burst::Close | Burst::Gift => GOLD,
        Burst::Hurt => BAD,
    }
}

const SPRAY: [(f32, f32); 8] = [
    (-1.0, -0.4),
    (1.0, -0.4),
    (-0.6, 0.6),
    (0.6, 0.6),
    (0.0, -1.0),
    (0.3, -0.8),
    (-1.0, 0.1),
    (0.9, 0.3),
];

fn flash(canvas: &mut Canvas, spark: Spark) {
    let (x, y, age) = (px(spark.at.0), px(spark.at.1), whole(spark.age));
    let (last, slow) = if spark.burst == Burst::Hit { (150, 40.0) } else { (420, 18.0) };
    let (size, reach) = ((3.0 - age / 200.0).max(0.5), age / slow);
    for (dx, dy) in SPRAY.into_iter().filter(|_| spark.age < last) {
        let at = area(reach.mul_add(dx, x), reach.mul_add(dy, y), (size, size));
        canvas.rect(at, colour_of(spark.burst));
    }
    praise(canvas, spark, (x, age.mul_add(-0.03, y - 10.0).max(40.0)));
}

fn praise(canvas: &mut Canvas, spark: Spark, (x, y): (f32, f32)) {
    let line = match spark.burst {
        Burst::Close => format!("{} +{}", text("close"), spark.points),
        Burst::Down | Burst::Gift if spark.points >= 100 => format!("+{}", spark.points),
        _ => return,
    };
    let wide = width(&line, 1.0);
    let left = (x - wide / 2.0).clamp(2.0, 318.0 - wide);
    canvas.text(&line, pen(1.0, colour_of(spark.burst)).at(left, y));
}
