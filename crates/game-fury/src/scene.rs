#![doc = "The scenery put behind every page, standing in the margins and along the foot of the window."]

use crate::frames::Page;
use crate::ninja::HERO;
use crate::scenery::{MOON, MOUNTAINS, PETAL, TORII};
use crate::shapes::Spot;
use crate::sprites::{Art, Origin, spots_of};

#[doc = "A shorthand for one place of a picture."]
const fn at(across: f32, high: f32, size: f32) -> Origin {
    Origin { across, high, size }
}

#[doc = "Every picture of the scenery with the place it stands, the mountains first."]
pub(crate) const PLACED: [(Art, Origin); 12] = [
    (MOUNTAINS, at(-3.7, 0.0, 0.3)),
    (MOON, at(7.4, 4.6, 0.14)),
    (TORII, at(7.15, 1.5, 0.1)),
    (HERO, at(-1.9, 1.6, 0.14)),
    (PETAL, at(-1.2, 5.5, 0.07)),
    (PETAL, at(-0.5, 6.4, 0.07)),
    (PETAL, at(-1.8, 4.2, 0.07)),
    (PETAL, at(-0.4, 3.5, 0.07)),
    (PETAL, at(7.6, 6.3, 0.07)),
    (PETAL, at(8.4, 3.2, 0.07)),
    (PETAL, at(7.3, 3.6, 0.07)),
    (PETAL, at(8.6, 5.8, 0.07)),
];

#[doc = "The boxes of the whole scenery."]
#[must_use]
pub(crate) fn scene_of() -> Vec<Spot> {
    PLACED.iter().flat_map(|(art, origin)| spots_of(art, *origin)).collect()
}

#[doc = "The page with the scenery drawn under everything it holds."]
#[must_use]
pub(crate) fn staged(page: Page) -> Page {
    let mut shapes = scene_of();
    shapes.extend(page.shapes);
    Page { shapes, ..page }
}
