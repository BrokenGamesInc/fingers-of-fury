#![doc = "The colours the front end draws the board in."]

#[doc = "The colour the window clears to, before any board is drawn."]
pub(crate) const SKY: [f32; 4] = [0.09, 0.09, 0.14, 1.0];

#[doc = "The colour of a block that still stands."]
pub(crate) const BLOCK: [f32; 4] = [0.85, 0.35, 0.35, 1.0];

#[doc = "The colour of the paddle."]
pub(crate) const PADDLE: [f32; 4] = [0.35, 0.75, 0.95, 1.0];

#[doc = "The colour of the ball."]
pub(crate) const BALL: [f32; 4] = [0.98, 0.9, 0.4, 1.0];

#[doc = "The colour the letters of the frame are drawn in."]
pub(crate) const INK: [f32; 4] = [0.95, 0.95, 0.98, 1.0];

#[doc = "The colour a letter of an item a page cannot open is drawn in."]
pub(crate) const DIM: [f32; 4] = [0.42, 0.42, 0.5, 1.0];
