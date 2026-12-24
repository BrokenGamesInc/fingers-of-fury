use super::Shown;
use super::board::{health, shade_of};
use crate::canvas::{Canvas, area};
use crate::palette::{CAP, DIM, GOLD, INK};
use crate::text::{pen, spelled, width};
use game_core::{Coach, ENOUGH, Finding, Habits, Health, Trouble, text};

const KINDS: [(Health, &str); 4] = [
    (Health::Good, "good"),
    (Health::Shaky, "soso"),
    (Health::Hard, "hard"),
    (Health::Unmet, "unmet"),
];
const FIRST: f32 = 92.0;
const STEP: f32 = 13.0;

#[doc = "What a trouble is about: its keys, its finger or its row."]
pub(super) fn subject(trouble: Trouble) -> String {
    let named = |name: String| text(&name).to_owned();
    match trouble {
        Trouble::Swap(one, other) => spelled(&[one, other]),
        Trouble::Miss(key) | Trouble::Slow(key) => spelled(&[key]),
        Trouble::Finger(finger) => named(format!("finger{finger}")),
        Trouble::Row(row) => named(format!("row{row}")),
        Trouble::Jumps | Trouble::Rush => named(format!("{}name", telling(trouble))),
    }
}

const fn telling(trouble: Trouble) -> &'static str {
    match trouble {
        Trouble::Swap(..) => "swap",
        Trouble::Miss(_) => "miss",
        Trouble::Slow(_) => "slow",
        Trouble::Finger(_) => "finger",
        Trouble::Row(_) => "row",
        _ => overall(trouble),
    }
}

const fn overall(trouble: Trouble) -> &'static str {
    if matches!(trouble, Trouble::Rush) { "rush" } else { "jumps" }
}

pub(super) fn sentence(trouble: Trouble) -> String {
    format!("{}: {}", subject(trouble), text(telling(trouble)))
}

pub(super) fn coach(canvas: &mut Canvas, shown: &Shown, coach: &Coach) {
    let habits = &shown.game.past().habits;
    overview(canvas, habits);
    if coach.picked().is_none() {
        return quiet(canvas, habits.ever());
    }
    findings(canvas, coach);
    offer(canvas, coach);
}

fn overview(canvas: &mut Canvas, habits: &Habits) {
    canvas.centred(text("item3"), pen(1.5, GOLD).at(0.0, 6.0));
    health(canvas, habits, 22.0);
    legend(canvas);
}

fn legend(canvas: &mut Canvas) {
    let mut x = 82.0;
    for (kind, name) in KINDS {
        canvas.rect(area(x, 74.0, (6.0, 6.0)), shade_of(kind).0);
        canvas.text(text(name), pen(1.0, DIM).at(x + 9.0, 74.0));
        x += width(text(name), 1.0) + 19.0;
    }
}

fn quiet(canvas: &mut Canvas, typed: u32) {
    let (told, count) = match typed {
        ENOUGH.. => (text("nothing"), String::new()),
        _ => (text("early"), format!("{} {typed}/{ENOUGH}", text("keysof"))),
    };
    canvas.centred(told, pen(1.0, INK).at(0.0, 100.0));
    canvas.centred(&count, pen(1.0, DIM).at(0.0, 114.0));
    canvas.centred(text("goon"), pen(1.0, GOLD).at(0.0, 134.0));
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
}

fn findings(canvas: &mut Canvas, coach: &Coach) {
    let mut y = FIRST;
    for (at, finding) in coach.findings.iter().enumerate() {
        row(canvas, (finding, at == coach.at), y);
        y += STEP;
    }
}

fn offer(canvas: &mut Canvas, coach: &Coach) {
    let game = text(&format!("game{}", coach.cabinet.number()));
    let line = format!("{}: {} {game}", text("measured"), text("then"));
    canvas.centred(&line, pen(1.0, GOLD).at(0.0, 135.0));
    canvas.centred(text("choose"), pen(1.0, INK).at(0.0, 147.0));
    canvas.centred(text("made"), pen(1.0, INK).at(0.0, 158.0));
    canvas.text(text("back"), pen(1.0, DIM).at(6.0, 169.0));
}

fn row(canvas: &mut Canvas, (finding, picked): (&Finding, bool), y: f32) {
    if picked {
        canvas.rect(area(6.0, y - 3.0, (308.0, 13.0)), CAP);
    }
    let ink = if picked { GOLD } else { INK };
    canvas.centred(&sentence(finding.trouble), pen(1.0, ink).at(0.0, y));
}
