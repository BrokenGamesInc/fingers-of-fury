#![doc = "The ninja and the shuriken, as pixel art."]

use crate::sprites::Art;

#[doc = "The dark blue cloth of the ninja suit."]
const SUIT: [f32; 4] = [0.14, 0.16, 0.3, 1.0];

#[doc = "The lighter blue where the light falls on the suit."]
const SHEEN: [f32; 4] = [0.28, 0.34, 0.55, 1.0];

#[doc = "The red of the headband and the sash."]
const SCARF: [f32; 4] = [0.9, 0.2, 0.22, 1.0];

#[doc = "The skin around the eyes."]
const SKIN: [f32; 4] = [0.96, 0.8, 0.62, 1.0];

#[doc = "The white of the eyes."]
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

#[doc = "The grey of the steel of a shuriken."]
const STEEL: [f32; 4] = [0.78, 0.82, 0.9, 1.0];

#[doc = "The dark grey at the heart of a shuriken."]
const HEART: [f32; 4] = [0.3, 0.32, 0.4, 1.0];

#[doc = "The colours of the ninja."]
const NINJA_COLOURS: [(u8, [f32; 4]); 5] =
    [(b'k', SUIT), (b'h', SHEEN), (b'r', SCARF), (b's', SKIN), (b'w', WHITE)];

#[doc = "The small ninja that stands in for the paddle."]
pub(crate) const NINJA: Art = Art {
    rows: &[
        "..kkkkk..",
        ".rrrrrrrr",
        ".ksswwsk.",
        "..kkkkk..",
        ".khkrkhk.",
        ".kkkrkkk.",
        ".kk...kk.",
    ],
    palette: &NINJA_COLOURS,
};

#[doc = "The big ninja that stands beside the pages."]
pub(crate) const HERO: Art = Art {
    rows: &[
        "....kkkk....",
        "...khkkkk...",
        "..rrrrrrrr.r",
        "..ksswwssk.r",
        "...kkkkkk...",
        "..khkkkkhk..",
        ".kkkkrrkkkk.",
        ".kkkkrrkkkk.",
        ".kkkkkkkkkk.",
        "..kkk..kkk..",
        "..kkk..kkk..",
        ".kkkk..kkkk.",
    ],
    palette: &NINJA_COLOURS,
};

#[doc = "The shuriken that stands in for the ball."]
pub(crate) const STAR: Art = Art {
    rows: &["...s...", "...s...", "..sds..", "sssdsss", "..sds..", "...s...", "...s..."],
    palette: &[(b's', STEEL), (b'd', HEART)],
};
