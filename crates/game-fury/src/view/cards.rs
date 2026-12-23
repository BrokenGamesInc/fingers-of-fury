use super::board::{colour_of, hands};
use crate::art::stamp;
use crate::canvas::Canvas;
use crate::palette::{GOLD, INK};
use crate::text::pen;
use game_core::{Card, Fight, finger_of, new_keys, text};

pub(super) fn card(canvas: &mut Canvas, fight: &Fight) {
    let Some((card, _)) = fight.card else { return };
    canvas.centred(&title(fight, card), pen(3.0, GOLD).at(0.0, 36.0));
    flawless(canvas, fight.bonus);
    if card == Card::Stage {
        keys(canvas, fight);
    }
}

fn flawless(canvas: &mut Canvas, bonus: u32) {
    if bonus > 0 {
        let line = format!("{} +{bonus}", text("flawless"));
        canvas.centred(&line, pen(1.0, INK).at(0.0, 62.0));
    }
}

fn title(fight: &Fight, card: Card) -> String {
    match card {
        Card::Stage => format!("{} {}", text("stage"), fight.stage + 1),
        Card::Wave => format!("{} {}", text("wave"), fight.wave + 1),
        Card::Boss => text("boss").to_owned(),
    }
}

fn keys(canvas: &mut Canvas, fight: &Fight) {
    let added = new_keys(fight.keys_lesson());
    let fingers: Vec<u8> = added.iter().map(|key| finger_of(*key)).collect();
    let names: Vec<String> = added.iter().map(|key| char::from(*key).to_string()).collect();
    let line = format!("{} {}", text("newkeys"), names.join(" "));
    let colour = colour_of(fingers.first().copied().unwrap_or(0));
    canvas.centred(&line, pen(1.5, colour).at(0.0, 74.0));
    hands(canvas, &fingers, stamp(115.0, 92.0, 0.6));
}
