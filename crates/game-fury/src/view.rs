mod arcade;
mod arena;
mod blows;
mod board;
mod cards;
mod coach;
mod drill;
mod fight;
pub(crate) mod foes;
mod hud;
mod learn;
mod maze;
mod menu;
pub(crate) mod raid;
mod report;
pub(crate) mod tags;
mod title;
mod wall;

use crate::canvas::{Canvas, TALL, WIDE, area};
use crate::palette::{BAD, GOLD, HILL, INK, NIGHT};
use crate::text::pen;
use game_core::{Cabinet, Fight, Game, Scene, text};
use game_save::Progress;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Feel {
    pub(crate) clock: u32,
    pub(crate) flash: u32,
    pub(crate) shake: u32,
    pub(crate) best: u32,
    pub(crate) away: bool,
    pub(crate) wide: bool,
    pub(crate) quiet: Quiet,
}

impl Feel {
    #[doc = "Whether something that blinks every so many milliseconds is lit now. In a calm game it always is."]
    pub(crate) const fn lit(self, ms: u32) -> bool {
        self.quiet.calm || (self.clock / ms).is_multiple_of(2)
    }

    #[doc = "Turns flashes, shaking and blinking off or on."]
    pub(crate) const fn turn_calm(&mut self) {
        self.quiet.calm = !self.quiet.calm;
        if self.quiet.calm {
            (self.flash, self.shake) = (0, 0);
        }
    }
}

#[doc = "What the player turned off: the sound, and the flashes and shaking."]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Quiet {
    pub(crate) muted: bool,
    pub(crate) calm: bool,
}

impl Quiet {
    #[doc = "The switches as the save keeps them."]
    pub(crate) fn row(self) -> Vec<u32> {
        [self.muted, self.calm].map(u32::from).to_vec()
    }

    pub(crate) fn of_row(off: &[u32]) -> Self {
        let held = |at: usize| off.get(at).is_some_and(|held| *held > 0);
        Self { muted: held(0), calm: held(1) }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Shown {
    pub(crate) game: Game,
    pub(crate) feel: Feel,
    pub(crate) progress: Progress,
    pub(crate) unsaved: bool,
    pub(crate) unread: bool,
    pub(crate) stayed: bool,
}

pub(crate) fn draw(shown: &Shown) -> Canvas {
    let mut canvas = Canvas::default();
    scenery(&mut canvas);
    screen(&mut canvas, shown);
    notices(&mut canvas, shown);
    if shown.feel.shake > 0 {
        canvas.shake(if (shown.feel.shake / 40).is_multiple_of(2) { 3.0 } else { -3.0 });
    }
    canvas
}

fn screen(canvas: &mut Canvas, shown: &Shown) {
    match shown.game.scene() {
        Scene::Title(item) => title::title(canvas, shown, *item),
        Scene::Menu => menu::menu(canvas, shown),
        Scene::Coach(coach) => coach::coach(canvas, shown, coach),
        Scene::Report(report) => report::report(canvas, report),
        scene => playing(canvas, shown, scene),
    }
}

fn notices(canvas: &mut Canvas, shown: &Shown) {
    warn(canvas, shown);
    if shown.game.paused() {
        paused(canvas);
    }
}

#[doc = "Tells that the progress could not be saved, on the pages with room for it at the top."]
fn warn(canvas: &mut Canvas, shown: &Shown) {
    let roomy = matches!(shown.game.scene(), Scene::Title(_) | Scene::Renew(_) | Scene::Report(_));
    if let Some(said) = warning(shown, roomy) {
        canvas.rect(area(40.0, 0.0, (240.0, 14.0)), NIGHT);
        canvas.centred(text(said), pen(1.0, BAD).at(0.0, 2.0));
    }
}

#[doc = "The text to warn with, if any. A refused exit is told on every page."]
const fn warning(shown: &Shown, roomy: bool) -> Option<&'static str> {
    match (shown.unsaved, shown.stayed, shown.unread && roomy) {
        (true, true, _) => Some("stayed"),
        (true, false, _) if roomy => Some("unsaved"),
        (_, _, true) => Some("unread"),
        _ => None,
    }
}

fn paused(canvas: &mut Canvas) {
    canvas.rect(area(70.0, 62.0, (180.0, 50.0)), NIGHT);
    canvas.centred(text("paused"), pen(2.0, GOLD).at(0.0, 70.0));
    canvas.centred(text("resume"), pen(1.0, INK).at(0.0, 96.0));
}

fn playing(canvas: &mut Canvas, shown: &Shown, scene: &Scene) {
    match scene {
        Scene::Drill(drill) => drill::drill(canvas, drill),
        Scene::Intro(intro) => learn::intro(canvas, intro),
        Scene::Quiz(quiz) => learn::quiz(canvas, quiz),
        Scene::Fight(fight) => fighting(canvas, shown, fight),
        Scene::Arcade(arcade) => arcade::arcade(canvas, arcade, shown),
        scene => plain(canvas, scene),
    }
}

fn plain(canvas: &mut Canvas, scene: &Scene) {
    match scene {
        Scene::Renew(sure) => title::renew(canvas, *sure),
        Scene::Credits => title::credits(canvas),
        _ => {}
    }
}

fn fighting(canvas: &mut Canvas, shown: &Shown, fight: &Fight) {
    let best = shown.progress.best_of(Cabinet::Fight.slot(fight.lesson));
    fight::fight(canvas, fight, Feel { best, ..shown.feel });
}

fn scenery(canvas: &mut Canvas) {
    canvas.rect(area(0.0, 0.0, (WIDE, TALL)), NIGHT);
    let hills = [(0.0, 150.0, 70.0), (50.0, 142.0, 60.0), (150.0, 154.0, 90.0)];
    for (x, y, wide) in hills.into_iter().chain([(230.0, 140.0, 90.0)]) {
        canvas.rect(area(x, y, (wide, TALL - y)), HILL);
    }
}
