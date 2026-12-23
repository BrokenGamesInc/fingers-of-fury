use crate::canvas::{Canvas, area};
use crate::palette::{Colour, INK, SKIN};

pub(crate) const HERO: [&str; 12] = [
    "....kkkk....",
    "...kkkkkk...",
    "..rrrrrrr...",
    ".r.sssksk...",
    "....ssss....",
    "..wwwwwwww..",
    ".sswwwwwwss.",
    "....kkkk....",
    "...wwwwww...",
    "...ww..ww...",
    "..ww....ww..",
    "..kk....kk..",
];

pub(crate) const PUNCH: [&str; 12] = [
    "....kkkk....",
    "...kkkkkk...",
    "..rrrrrrr...",
    ".r.sssksk...",
    "....ssss....",
    "..wwwwwwwwss",
    "..wwwwww..ss",
    ".sskkkk.....",
    "...wwwwww...",
    "..ww...www..",
    ".ww......ww.",
    ".kk......kk.",
];

pub(crate) const KICK: [&str; 12] = [
    "..kkkk......",
    ".kkkkkk.....",
    "rrrrrrr.....",
    "..sssksk....",
    "...ssss.....",
    ".wwwwwww....",
    "sswwwwwwss..",
    "...kkkkwwwkk",
    "...wwwwwwwkk",
    "...ww.......",
    "...ww.......",
    "..kkk.......",
];

pub(crate) const GRUNT: [&str; 12] = [
    "....pppp....",
    "...pppppp...",
    "...ssksks...",
    "....ssss....",
    "..pppppppp..",
    ".sspppppps..",
    "....pppppss.",
    "....kkkk....",
    "...pppppp...",
    "...pp..pp...",
    "...pp..pp...",
    "..kkk..kkk..",
];

pub(crate) const RUNNER: [&str; 12] = [
    "............",
    "......gggg..",
    ".....ggsksk.",
    "..r.gggsss..",
    "...rgggg....",
    "ssgggggg....",
    "..ggggggss..",
    "...kkkk.....",
    "..ggggggg...",
    ".gg.....gg..",
    "gg.......gg.",
    "k.........kk",
];

pub(crate) const GUARD: [&str; 12] = [
    "...eeeeee...",
    "..eeeeeeee..",
    "..eskssksee.",
    "...ssssss...",
    ".ooooooooyy.",
    "oooooooooyyy",
    "ssoooooooyyy",
    "ssokkkkooyyy",
    ".oooooooooy.",
    "..ooo..ooo..",
    "..ooo..ooo..",
    ".kkkk..kkkk.",
];

pub(crate) const DODGER: [&str; 12] = [
    ".....tt.....",
    "....tttt....",
    "...ttwtwt...",
    "....tttt....",
    ".t..tttt..t.",
    "..ttttttt t.",
    "...ttttttt..",
    "....rrrr....",
    "....tttt....",
    "...tt..tt...",
    "..tt....tt..",
    "..k......k..",
];

pub(crate) const BOSS: [&str; 16] = [
    "..y..........y..",
    "..yy..rrrr..yy..",
    "...yyrrrrrryy...",
    "....rsssssssr...",
    "....swkssswks...",
    "....ssssssss....",
    ".....skkkks.....",
    "..rrrryyyyrrrr..",
    ".rrrrrryyrrrrrr.",
    "sssrrrrrrrrrrsss",
    "sss.rrrrrrrr.sss",
    "....kkkyykkk....",
    "...rrrrrrrrrr...",
    "...rrrr..rrrr...",
    "..rrrr....rrrr..",
    ".kkkkk....kkkkk.",
];

const MARKS: [(u8, Colour); 11] = [
    (b'k', [0.1, 0.1, 0.18, 1.0]),
    (b'r', [0.9, 0.2, 0.22, 1.0]),
    (b's', SKIN),
    (b'w', INK),
    (b'p', [0.55, 0.36, 0.75, 1.0]),
    (b'g', [0.3, 0.72, 0.42, 1.0]),
    (b'e', [0.55, 0.57, 0.65, 1.0]),
    (b'o', [0.9, 0.52, 0.2, 1.0]),
    (b'y', [0.98, 0.8, 0.3, 1.0]),
    (b't', [0.2, 0.7, 0.82, 1.0]),
    (b'h', [0.28, 0.34, 0.55, 1.0]),
];

fn colour_of(mark: u8) -> Option<Colour> {
    MARKS.iter().find(|(key, _)| *key == mark).map(|(_, colour)| *colour)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Stamp {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) size: f32,
    pub(crate) flip: bool,
}

pub(crate) const fn stamp(x: f32, y: f32, size: f32) -> Stamp {
    Stamp { x, y, size, flip: false }
}

impl Stamp {
    pub(crate) const fn facing_left(self, flip: bool) -> Self {
        Self { flip, ..self }
    }
}

impl Canvas {
    pub(crate) fn art(&mut self, rows: &[&str], mut to: Stamp) {
        for row in rows {
            self.art_row(row, to);
            to.y += to.size;
        }
    }

    fn art_row(&mut self, row: &str, mut to: Stamp) {
        let mut marks: Vec<u8> = row.bytes().collect();
        if to.flip {
            marks.reverse();
        }
        for mark in marks {
            self.dot(mark, to);
            to.x += to.size;
        }
    }

    fn dot(&mut self, mark: u8, to: Stamp) {
        if let Some(colour) = colour_of(mark) {
            self.rect(area(to.x, to.y, (to.size, to.size)), colour);
        }
    }
}
