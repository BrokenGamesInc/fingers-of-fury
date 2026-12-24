use super::coach::{sentence, subject};
use crate::art::{HERO, stamp};
use crate::bosses::BOSSES;
use crate::canvas::Canvas;
use crate::palette::{DIM, GOLD, INK};
use crate::text::{pen, width};
use game_core::{Mode, Quiz, Report, Task, text};

fn headline(report: &Report) -> &'static str {
    if report.champion { text("champion") } else { outcome(report) }
}

fn outcome(report: &Report) -> &'static str {
    let (short, done) = match report.task {
        Task::Review => ("warmed", "warmed"),
        Task::Scroll => ("scrolled", "scrolled"),
        Task::Lesson => ways(report),
    };
    text(if report.passed { done } else { short })
}

const fn ways(report: &Report) -> (&'static str, &'static str) {
    if report.practice.is_some() {
        practised(report.mode)
    } else if report.guided {
        taught(report.mode)
    } else {
        names(report.mode)
    }
}

const fn practised(mode: Option<Mode>) -> (&'static str, &'static str) {
    if mode.is_none() { ("drilled", "drilled") } else { ("lost", "trained") }
}

#[doc = "What a report says on the way from lesson to lesson."]
const fn taught(mode: Option<Mode>) -> (&'static str, &'static str) {
    if matches!(mode, Some(Mode::Real)) { ("retry", "learned") } else { names(mode) }
}

const fn names(mode: Option<Mode>) -> (&'static str, &'static str) {
    match mode {
        None => ("quizfail", "passed"),
        Some(Mode::Spar) => ("again", "ready"),
        Some(Mode::Real) => ("lost", "won"),
    }
}

fn lines(report: &Report) -> Vec<String> {
    let (tally, plain) = (&report.tally, report.practice.is_none());
    let count = |name: &str, count: u32| format!("{} {count}", text(name));
    let right = first_try(report).unwrap_or_else(|| count("accuracy", tally.accuracy()));
    let counts = [right, count("chain", tally.chain), count("speed", tally.speed())];
    let reached = report.mode.filter(|_| plain).map(|_| reached(report));
    let advice = report.advice().map(|held| sentence(held.trouble));
    let more = reached.into_iter().chain(relearn(report)).chain(changed(report));
    counts.into_iter().chain(more).chain(advice).collect()
}

#[doc = "What a test is judged by, and what it takes when that was not enough."]
fn first_try(report: &Report) -> Option<String> {
    let (right, all, needed) = (report.first_try?, Quiz::prompts(), Quiz::needed());
    let line = format!("{} {right} {} {all}", text("firsttry"), text("of"));
    let short = right < needed && report.task == Task::Lesson;
    Some(if short { format!("{line}, {} {needed}", text("need")) } else { line })
}

#[doc = "The keys a failed test asks for again."]
fn relearn(report: &Report) -> Option<String> {
    let keys: Vec<String> = report.missed.iter().map(|key| char::from(*key).to_string()).collect();
    (!keys.is_empty()).then(|| format!("{}  {}", text("relearn"), keys.join(" ")))
}

#[doc = "What the practice was about, before it and in it."]
fn changed(report: &Report) -> Option<String> {
    let practice = report.practice.as_ref()?;
    let unit = text(if practice.trouble.timed() { "ms" } else { "accuracy" });
    let (name, before, now) = (subject(practice.trouble), practice.before, report.now?);
    Some(format!("{name}  {unit}  {} {before}  {} {now}", text("before"), text("now")))
}

#[doc = "The champion of the games has mastered the keys only once every lesson is learned."]
fn mastery(unlearned: usize) -> String {
    if unlearned == 0 {
        text("master").to_owned()
    } else {
        format!("{} {unlearned}", text("pupil"))
    }
}

fn reached(report: &Report) -> String {
    if report.champion {
        return mastery(report.unlearned);
    }
    let game = text(&format!("game{}", report.cabinet.number()));
    format!("{game}  {} {}", text("level"), report.level)
}

pub(super) fn report(canvas: &mut Canvas, report: &Report) {
    top(canvas, report);
    if report.mode.is_some() {
        verdict(canvas, report);
    }
    details(canvas, report);
    ways_out(canvas, report);
}

fn ways_out(canvas: &mut Canvas, report: &Report) {
    if report.ready() {
        canvas.centred(text("next"), pen(1.5, INK).at(0.0, 154.0));
    }
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
    if report.advice().is_some() {
        let line = text("practise");
        canvas.text(line, pen(1.0, GOLD).at(314.0 - width(line, 1.0), 169.0));
    }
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
