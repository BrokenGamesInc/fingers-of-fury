use crate::canvas::Canvas;
use crate::palette::{DIM, GOLD, INK};
use crate::text::pen;
use game_core::{Mode, Report, text};

fn headline(report: &Report) -> &'static str {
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
    [speed, format!("{} {}", text("stage"), report.stage)]
}

pub(super) fn report(canvas: &mut Canvas, report: &Report) {
    canvas.centred(headline(report), pen(1.0, GOLD).at(0.0, 14.0));
    if report.mode.is_some() {
        verdict(canvas, report);
    }
    details(canvas, report);
    canvas.centred(text("next"), pen(1.5, INK).at(0.0, 150.0));
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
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
