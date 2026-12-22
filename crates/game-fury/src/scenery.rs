#![doc = "The scenery behind the pages: mountains, a moon, a torii gate and falling petals, as pixel art."]

use crate::sprites::Art;

#[doc = "The dark blue of the far mountains."]
const FAR: [f32; 4] = [0.13, 0.14, 0.24, 1.0];

#[doc = "The paler blue of the snow on the peaks."]
const SNOW: [f32; 4] = [0.18, 0.2, 0.32, 1.0];

#[doc = "The pale yellow of the moon."]
const MOON_LIT: [f32; 4] = [0.98, 0.93, 0.62, 1.0];

#[doc = "The darker yellow of the craters on the moon."]
const MOON_PIT: [f32; 4] = [0.85, 0.78, 0.45, 1.0];

#[doc = "The red lacquer of the torii gate."]
const LACQUER: [f32; 4] = [0.78, 0.18, 0.2, 1.0];

#[doc = "The black of the roof beam of the gate."]
const BEAM: [f32; 4] = [0.1, 0.08, 0.1, 1.0];

#[doc = "The pink of a cherry blossom petal."]
const PINK: [f32; 4] = [0.98, 0.7, 0.8, 1.0];

#[doc = "The ridge of mountains along the foot of the scene, 48 pixels wide."]
pub(crate) const MOUNTAINS: Art = Art {
    rows: &[
        "..........................nnn...................",
        ".....nnn................nnnnnnn......nnn........",
        "...mmmmmmm.....mmm....mmmmmmmmmmm..mmmmmmm......",
        ".mmmmmmmmmmm.mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm.",
        "mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm",
        "mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm",
    ],
    palette: &[(b'm', FAR), (b'n', SNOW)],
};

#[doc = "The moon."]
pub(crate) const MOON: Art = Art {
    rows: &[
        "...yyy...",
        ".yyyyyyy.",
        ".yyyyyyy.",
        "yyycyyyyy",
        "yyyyyyyyy",
        "yyyyyycyy",
        ".yyyyyyy.",
        ".yyyyyyy.",
        "...yyy...",
    ],
    palette: &[(b'y', MOON_LIT), (b'c', MOON_PIT)],
};

#[doc = "A torii gate."]
pub(crate) const TORII: Art = Art {
    rows: &[
        "bbbbbbbbbbbbbbbbb",
        "rrrrrrrrrrrrrrrrr",
        ".rrrrrrrrrrrrrrr.",
        "....rr.....rr....",
        "..rrrrrrrrrrrrr..",
        "....rr.....rr....",
        "....rr.....rr....",
        "....rr.....rr....",
        "....rr.....rr....",
    ],
    palette: &[(b'r', LACQUER), (b'b', BEAM)],
};

#[doc = "A spark: the flash where a column of the wall broke."]
pub(crate) const SPARK: Art =
    Art { rows: &["..y..", ".yyy.", "yyyyy", ".yyy.", "..y.."], palette: &[(b'y', MOON_LIT)] };

#[doc = "One petal of cherry blossom."]
pub(crate) const PETAL: Art = Art { rows: &[".p.", "ppp", ".p."], palette: &[(b'p', PINK)] };
