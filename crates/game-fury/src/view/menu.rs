use super::Shown;
use crate::art::{HERO, stamp};
use crate::canvas::{Canvas, area};
use crate::palette::{CAP, DIM, GOLD, INK};
use crate::text::pen;
use game_core::{WORLD, keys_of, lesson_count, new_keys, text};

pub(super) fn menu(canvas: &mut Canvas, shown: &Shown) {
    canvas.centred(text("title"), pen(3.0, GOLD).at(0.0, 8.0));
    canvas.art(&HERO, stamp(6.0, 4.0, 2.0));
    grid(canvas, shown);
    picked(canvas, shown);
    canvas.centred(text("pick"), pen(1.0, INK).at(0.0, 155.0));
    canvas.text(text("sound"), pen(1.0, DIM).at(6.0, 169.0));
}

fn grid(canvas: &mut Canvas, shown: &Shown) {
    for level in 0..lesson_count() {
        entry(canvas, shown, level);
    }
    for world in 0..lesson_count().div_ceil(WORLD) {
        heading(canvas, world);
    }
}

fn column(world: usize) -> f32 {
    f32::from(u8::try_from(world).unwrap_or(0)).mul_add(106.0, 4.0)
}

fn heading(canvas: &mut Canvas, world: usize) {
    let name = text(&format!("world{world}"));
    let short = name.strip_prefix("THE ").unwrap_or(name);
    canvas.text(short, pen(1.0, GOLD).at(column(world) + 4.0, 38.0));
}

fn label(level: usize) -> String {
    let added: Vec<String> =
        new_keys(level).iter().map(|key| char::from(*key).to_string()).collect();
    format!("{:>2}  {}", level + 1, added.join(" "))
}

fn entry(canvas: &mut Canvas, shown: &Shown, level: usize) {
    let x = column(level / WORLD);
    let y = f32::from(u8::try_from(level % WORLD).unwrap_or(0)).mul_add(15.0, 52.0);
    cursor(canvas, shown.game.lesson() == level, (x, y));
    let open = level < shown.game.unlocked();
    canvas.text(&label(level), pen(1.0, if open { INK } else { DIM }).at(x + 6.0, y));
    if !open {
        canvas.rect(area(x + 80.0, y, (7.0, 6.0)), DIM);
    }
}

fn cursor(canvas: &mut Canvas, here: bool, (x, y): (f32, f32)) {
    if here {
        canvas.rect(area(x, y - 4.0, (100.0, 14.0)), CAP);
    }
}

fn picked(canvas: &mut Canvas, shown: &Shown) {
    let level = shown.game.lesson();
    let mut line = format!("{} {}   {} KEYS", text("level"), level + 1, keys_of(level).len());
    let best = shown.progress.best_of(level);
    if best > 0 {
        line = format!("{line}   {} {best}", text("best"));
    }
    canvas.centred(&line, pen(1.0, GOLD).at(0.0, 136.0));
}
