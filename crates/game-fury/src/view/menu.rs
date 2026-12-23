use super::Shown;
use crate::art::{NINJA, stamp};
use crate::canvas::{Canvas, area};
use crate::palette::{CAP, DIM, GOLD, INK};
use crate::text::pen;
use game_core::{keys_of, lesson_count, new_keys, text};

pub(super) fn menu(canvas: &mut Canvas, shown: &Shown) {
    canvas.centred(text("title"), pen(3.0, GOLD).at(0.0, 10.0));
    canvas.art(&NINJA, stamp(40.0, 62.0, 4.0));
    for lesson in 0..lesson_count() {
        entry(canvas, shown, lesson);
    }
    canvas.centred(text("pick"), pen(1.0, INK).at(0.0, 152.0));
    canvas.text(text("sound"), pen(1.0, DIM).at(6.0, 169.0));
}

fn label(lesson: usize) -> String {
    let added: Vec<String> =
        new_keys(lesson).iter().map(|key| char::from(*key).to_string()).collect();
    format!("{}   {}   {} KEYS", lesson + 1, added.join(" "), keys_of(lesson).len())
}

fn entry(canvas: &mut Canvas, shown: &Shown, lesson: usize) {
    let y = f32::from(u8::try_from(lesson).unwrap_or(0)).mul_add(18.0, 52.0);
    if shown.game.lesson() == lesson {
        canvas.rect(area(108.0, y - 4.0, (200.0, 15.0)), CAP);
    }
    let open = lesson < shown.game.unlocked();
    canvas.text(&label(lesson), pen(1.0, if open { INK } else { DIM }).at(114.0, y));
    canvas.text(&note(shown, lesson), pen(1.0, if open { GOLD } else { DIM }).at(226.0, y));
}

fn note(shown: &Shown, lesson: usize) -> String {
    if lesson >= shown.game.unlocked() {
        return text("locked").to_owned();
    }
    match shown.progress.best_of(lesson) {
        0 => String::new(),
        best => format!("{} {best}", text("best")),
    }
}
