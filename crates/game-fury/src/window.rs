#![doc = "One count of window pixels as board cells."]

#[doc = "One count of window pixels as board cells."]
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "a window counts pixels, and the API hands the count over as u32"
)]
#[must_use]
pub(crate) const fn cells_of(held: u32) -> f32 {
    held as f32
}
