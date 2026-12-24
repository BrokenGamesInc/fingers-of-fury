use super::coach::sentence;
use super::learn::help;
use crate::canvas::{Canvas, area, whole};
use crate::palette::{Colour, DIM, GOLD, INK};
use crate::text::{pen, spelled, width};
use game_core::{Drill, text};

const SIZE: f32 = 2.0;
const LETTER: f32 = 12.0;

pub(super) fn drill(canvas: &mut Canvas, drill: &Drill) {
    canvas.centred(&sentence(drill.trouble), pen(1.0, GOLD).at(0.0, 10.0));
    line(canvas, drill);
    let shown = drill.lines == 0 || drill.slips > 0;
    help(canvas, drill.wanted().filter(|_| shown));
    footer(canvas, drill);
}

fn line(canvas: &mut Canvas, drill: &Drill) {
    let line = String::from_utf8_lossy(&drill.line).into_owned();
    let mut x = (320.0 - width(&line, SIZE)) / 2.0;
    for (at, key) in drill.line.iter().enumerate() {
        let ink = ink(drill, at);
        canvas.text(&spelled(&[*key]), pen(SIZE, ink).at(x, 34.0));
        x += LETTER;
    }
    underline(canvas, drill, width(&line, SIZE));
}

fn underline(canvas: &mut Canvas, drill: &Drill, wide: f32) {
    let left = whole(u32::try_from(drill.at).unwrap_or(0)).mul_add(LETTER, (320.0 - wide) / 2.0);
    canvas.rect(area(left, 51.0, (10.0, 2.0)), GOLD);
}

const fn ink(drill: &Drill, at: usize) -> Colour {
    if at < drill.at {
        DIM
    } else if at == drill.at {
        GOLD
    } else {
        INK
    }
}

fn footer(canvas: &mut Canvas, drill: &Drill) {
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
    let line = format!("{} {}/{}", text("lines"), drill.clean, Drill::goal());
    canvas.text(&line, pen(1.0, INK).at(314.0 - width(&line, 1.0), 169.0));
}
