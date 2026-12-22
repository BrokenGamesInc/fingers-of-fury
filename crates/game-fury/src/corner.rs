#![doc = "Where one box on the board sits in the window, in clip units."]

use crate::shapes::{Spot, cells_of};

#[doc = "How many clip units one board cell is, across and up."]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Fit {
    #[doc = "How many clip units one board cell is across."]
    pub wide: f32,
    #[doc = "How many clip units one board cell is up."]
    pub tall: f32,
    #[doc = "Where the left edge of the board sits, in clip units."]
    pub left: f32,
    #[doc = "Where the floor of the board sits, in clip units."]
    pub low: f32,
}

#[doc = "The fit of a window of one width and height: the board stays square and sits in the middle."]
#[must_use]
pub(crate) fn fit(width: f32, height: f32) -> Fit {
    let (width, height) = (width.max(1.0), height.max(1.0));
    let side = width.min(height);
    let cell = 2.0 * side / cells_of();
    Fit { wide: cell / width, tall: cell / height, left: -side / width, low: -side / height }
}

#[doc = "The span of a box, in clip units: its near corner and how far it runs."]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Span {
    #[doc = "Where the near corner sits across, in clip units."]
    pub near: f32,
    #[doc = "Where the near corner sits up, in clip units."]
    pub low: f32,
    #[doc = "How far the box runs across, in clip units."]
    pub wide: f32,
    #[doc = "How far the box runs up, in clip units."]
    pub tall: f32,
}

#[doc = "Where a box sits, in clip units, with the fit applied."]
#[must_use]
pub(crate) const fn corner_of(fit: Fit, spot: &Spot) -> [f32; 2] {
    let across = fit.wide.mul_add(spot.across, fit.left);
    let high = fit.tall.mul_add(spot.high, fit.low);
    [across, high]
}

#[doc = "How far a box runs, in clip units, with the fit applied."]
#[must_use]
pub(crate) const fn run_of(fit: Fit, spot: &Spot) -> [f32; 2] {
    [fit.wide * spot.wide, fit.tall * spot.tall]
}

#[doc = "The span of a box, in clip units, with the fit applied."]
#[must_use]
pub(crate) const fn span_of(fit: Fit, spot: &Spot) -> Span {
    let [near, low] = corner_of(fit, spot);
    let [wide, tall] = run_of(fit, spot);
    Span { near, low, wide, tall }
}

#[doc = "The six points of one box, two triangles, two floats to a point."]
#[must_use]
pub(crate) const fn box_of(fit: Fit, spot: &Spot) -> [f32; 12] {
    let span = span_of(fit, spot);
    let [left, right] = [span.near, span.near + span.wide];
    let [low, top] = [span.low, span.low + span.tall];
    [left, low, right, low, right, top, left, low, right, top, left, top]
}
