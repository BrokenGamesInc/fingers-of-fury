use crate::palette::Colour;

pub(crate) const WIDE: f32 = 320.0;
pub(crate) const TALL: f32 = 180.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Area {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) wide: f32,
    pub(crate) tall: f32,
}

impl Area {
    #[doc = "True when two areas share some of the canvas."]
    pub(crate) fn meets(self, other: Self) -> bool {
        let across = self.x < other.x + other.wide && other.x < self.x + self.wide;
        across && self.y < other.y + other.tall && other.y < self.y + self.tall
    }
}

pub(crate) const fn area(x: f32, y: f32, size: (f32, f32)) -> Area {
    Area { x, y, wide: size.0, tall: size.1 }
}

#[derive(Debug, Default)]
pub(crate) struct Canvas {
    pub(crate) quads: Vec<(Area, Colour)>,
}

impl Canvas {
    pub(crate) fn rect(&mut self, at: Area, colour: Colour) {
        self.quads.push((at, colour));
    }

    pub(crate) fn shake(&mut self, by: f32) {
        for (at, _) in self.quads.iter_mut().skip(1) {
            at.x += by;
        }
    }
}

pub(crate) fn whole(value: u32) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

pub(crate) fn px(thousandths: i32) -> f32 {
    f32::from(i16::try_from(thousandths / 10).unwrap_or(i16::MAX)) / 100.0
}

pub(crate) fn part(done: u32, all: u32) -> f32 {
    whole(done.min(all)) / whole(all.max(1))
}
