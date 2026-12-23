use crate::art::{HERO, stamp};
use crate::bosses::BOSSES;
use crate::canvas::Canvas;
use crate::palette::{DIM, GOLD, INK};
use crate::text::pen;
use game_core::{Mode, Report, text};

fn headline(report: &Report) -> &'static str {
    if report.champion { text("champion") } else { outcome(report) }
}

fn outcome(report: &Report) -> &'static str {
    match (report.mode, report.passed) {
        (None, true) => text("passed"),
        (None, false) => text("quizfail"),
        (Some(Mode::Spar), true) => text("ready"),
        (Some(Mode::Spar), false) => text("again"),
        (Some(Mode::Real), true) => text("won"),
        (Some(Mode::Real), false) => text("lost"),
    }
}

fn lines(report: &Report) -> Vec<String> {
    let tally = &report.tally;
    let mut lines = vec![
        format!("{} {}", text("accuracy"), tally.accuracy()),
        format!("{} {}", text("chain"), tally.chain),
    ];
    lines.extend(report.mode.iter().flat_map(|_| fought(report)));
    lines.extend(tally.weakest().map(|key| format!("{} {}", text("weak"), char::from(key))));
    lines
}

fn fought(report: &Report) -> [String; 2] {
    let speed = format!("{} {}", text("speed"), report.tally.speed());
    [speed, reached(report)]
}

fn reached(report: &Report) -> String {
    if report.champion {
        return text("master").to_owned();
    }
    format!("{} {}", text("level"), report.level)
}

pub(super) fn report(canvas: &mut Canvas, report: &Report) {
    top(canvas, report);
    if report.mode.is_some() {
        verdict(canvas, report);
    }
    details(canvas, report);
    canvas.centred(text("next"), pen(1.5, INK).at(0.0, 150.0));
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
}

fn top(canvas: &mut Canvas, report: &Report) {
    let size = if report.champion { 2.0 } else { 1.0 };
    canvas.centred(headline(report), pen(size, GOLD).at(0.0, 12.0));
    if report.champion {
        parade(canvas);
    }
}

fn parade(canvas: &mut Canvas) {
    canvas.art(&HERO, stamp(26.0, 56.0, 4.0));
    for (boss, y) in BOSSES.iter().zip([28.0, 76.0, 124.0]) {
        canvas.art(boss, stamp(256.0, y, 2.5).facing_left(true));
    }
}

fn details(canvas: &mut Canvas, report: &Report) {
    let mut y = 82.0;
    for line in lines(report) {
        canvas.centred(&line, pen(1.0, INK).at(0.0, y));
        y += 14.0;
    }
}

fn verdict(canvas: &mut Canvas, report: &Report) {
    let score = format!("{} {}", text("score"), report.score);
    canvas.centred(&score, pen(2.0, INK).at(0.0, 32.0));
    let rank = format!("{} {}", text("rank"), char::from(report.rank()));
    canvas.centred(&rank, pen(2.5, GOLD).at(0.0, 54.0));
}
