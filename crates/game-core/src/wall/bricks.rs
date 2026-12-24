use crate::data::text;
use crate::run::Run;
use crate::spark::Spot;

#[doc = "Bricks in one row."]
pub const COLUMNS: usize = 16;
#[doc = "The width and height of a brick in thousandths of a pixel."]
pub const BRICK: (i32, i32) = (20_000, 8_000);
const TOP: i32 = 46_000;
const LAYOUTS: usize = 15;

#[doc = "The wall: one mark for each place, a digit for the hits it takes, a star for a bomb."]
#[derive(Debug, Clone, Default)]
pub struct Bricks {
    #[doc = "The marks, row by row; a dot is a gap."]
    pub cells: Vec<u8>,
}

impl Bricks {
    pub(super) fn new(run: &Run) -> Self {
        let wave = usize::try_from(run.wave).unwrap_or(0);
        let number = (run.level() * 2 + wave) % LAYOUTS;
        let name = if run.boss() { "wallboss".to_owned() } else { format!("wall{number}") };
        let armour = u8::try_from(run.level() / 5).unwrap_or(0);
        let cells = text(&name).bytes().filter(|mark| *mark != b'/');
        Self { cells: cells.map(|mark| armoured(mark, armour)).collect() }
    }

    #[doc = "The top left corner of a place in the wall."]
    #[must_use]
    pub fn corner(place: usize) -> Spot {
        let count = |held: usize| i32::try_from(held).unwrap_or(0);
        (count(place % COLUMNS) * BRICK.0, count(place / COLUMNS) * BRICK.1 + TOP)
    }

    pub(super) fn middle(place: usize) -> Spot {
        let (x, y) = Self::corner(place);
        (x + BRICK.0 / 2, y + BRICK.1 / 2)
    }

    pub(super) fn at(&self, spot: Spot) -> Option<usize> {
        let column = usize::try_from(spot.0.div_euclid(BRICK.0)).ok()?;
        let row = usize::try_from((spot.1 - TOP).div_euclid(BRICK.1)).ok()?;
        let place = row * COLUMNS + column;
        self.stands(place).then_some(place).filter(|_| column < COLUMNS)
    }

    pub(super) fn stands(&self, place: usize) -> bool {
        self.cells.get(place).is_some_and(|mark| *mark != b'.')
    }

    pub(super) fn standing(&self) -> Vec<usize> {
        (0..self.cells.len()).filter(|place| self.stands(*place)).collect()
    }

    pub(super) fn gaps(&self) -> Vec<usize> {
        (0..self.cells.len()).filter(|place| !self.stands(*place)).collect()
    }

    fn chip(&mut self, place: usize) -> u8 {
        let Some(mark) = self.cells.get_mut(place) else { return b'.' };
        let before = *mark;
        *mark = if matches!(before, b'2'..=b'9') { before - 1 } else { b'.' };
        before
    }

    #[doc = "Hits a brick so many times and gives its last mark."]
    pub(super) fn batter(&mut self, place: usize, force: u32) -> u8 {
        let marks: Vec<u8> = (0..force).map(|_| self.chip(place)).collect();
        marks.into_iter().rfind(|mark| *mark != b'.').unwrap_or(b'1')
    }

    pub(super) fn mend(&mut self, place: usize) {
        if let Some(mark) = self.cells.get_mut(place) {
            *mark = b'1';
        }
    }

    pub(super) fn around(place: usize) -> Vec<usize> {
        let column = place % COLUMNS;
        let near = |other: &usize| (other % COLUMNS).abs_diff(column) <= 1;
        let row = place / COLUMNS;
        let from = row.saturating_sub(1) * COLUMNS;
        (from..(row + 2) * COLUMNS).filter(near).filter(|other| *other != place).collect()
    }
}

const fn armoured(mark: u8, armour: u8) -> u8 {
    if matches!(mark, b'2'..=b'3') { mark + armour } else { mark }
}
