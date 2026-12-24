use super::board::{colour_of, hands};
use crate::art::stamp;
use crate::canvas::{Canvas, area};
use crate::palette::{CAP, GOLD, INK, NIGHT};
use crate::text::{pen, spelled};
use game_core::{Cabinet, Card, finger_of, new_keys, text};

const MOST: usize = 5;

#[derive(Debug, Clone)]
pub(super) struct Billing {
    pub(super) card: Card,
    pub(super) level: usize,
    pub(super) wave: u32,
    pub(super) bonus: u32,
    pub(super) name: &'static str,
    pub(super) game: Cabinet,
    #[doc = "The keys a made to measure run is about."]
    pub(super) about: Option<Vec<u8>>,
}

pub(super) fn place_name(level: usize, wave: u32) -> String {
    format!("{} {}-{}", text("level"), level + 1, wave + 1)
}

pub(super) fn card(canvas: &mut Canvas, billing: &Billing) {
    let opening = billing.card == Card::Stage;
    panel(canvas, if opening { 128.0 } else { 50.0 });
    canvas.centred(billing.name, pen(1.0, INK).at(0.0, 45.0));
    canvas.centred(&title(billing), pen(2.0, GOLD).at(0.0, 56.0));
    flawless(canvas, billing.bonus);
    if opening {
        lesson(canvas, billing);
    }
}

fn panel(canvas: &mut Canvas, tall: f32) {
    canvas.rect(area(30.0, 38.0, (260.0, tall)), CAP);
    canvas.rect(area(32.0, 40.0, (256.0, tall - 4.0)), NIGHT);
}

fn flawless(canvas: &mut Canvas, bonus: u32) {
    if bonus > 0 {
        let line = format!("{} +{bonus}", text("flawless"));
        canvas.centred(&line, pen(1.0, INK).at(0.0, 75.0));
    }
}

fn title(billing: &Billing) -> String {
    match billing.card {
        Card::Stage => format!("{} {}", text("level"), billing.level + 1),
        Card::Wave => format!("{} {}", text("wave"), billing.wave + 1),
        Card::Boss => text("boss").to_owned(),
    }
}

fn lesson(canvas: &mut Canvas, billing: &Billing) {
    let number = billing.game.number();
    let trick = billing.game == Cabinet::Fight && billing.level % 2 == 1;
    let tip = if trick { "trick".to_owned() } else { format!("tip{number}") };
    canvas.centred(text(&format!("how{number}")), pen(1.0, INK).at(0.0, 142.0));
    canvas.centred(text(&tip), pen(1.0, GOLD).at(0.0, 153.0));
    keys(canvas, billing);
}

fn keys(canvas: &mut Canvas, billing: &Billing) {
    let mut keys = billing.about.clone().unwrap_or_else(|| new_keys(billing.level).to_vec());
    keys.truncate(MOST);
    let title = text(if billing.about.is_some() { "yourkeys" } else { "newkeys" });
    let fingers: Vec<u8> = keys.iter().map(|key| finger_of(*key)).collect();
    let colour = colour_of(fingers.first().copied().unwrap_or(0));
    let line = format!("{title} {}", spelled(&keys));
    canvas.centred(&line, pen(1.5, colour).at(0.0, 86.0));
    hands(canvas, &fingers, stamp(118.0, 102.0, 0.5));
}
