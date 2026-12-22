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

#[doc = "The colour of the key hint at the head of a menu row."]
pub(crate) const ACCENT: [f32; 4] = [0.98, 0.78, 0.3, 1.0];

#[doc = "The colour of a key cap of the on screen keyboard."]
pub(crate) const CAP: [f32; 4] = [0.2, 0.2, 0.3, 1.0];

#[doc = "The colour of a key cap the lesson has already taught."]
pub(crate) const CAP_LEARNED: [f32; 4] = [0.3, 0.32, 0.45, 1.0];

#[doc = "The colour of the letter a tap just got wrong."]
pub(crate) const BAD: [f32; 4] = [0.95, 0.35, 0.35, 1.0];

#[doc = "The colours of the eight fingers, left little finger first."]
pub(crate) const FINGERS: [[f32; 4]; 8] = [
    [0.85, 0.45, 0.85, 1.0],
    [0.5, 0.5, 0.95, 1.0],
    [0.35, 0.75, 0.95, 1.0],
    [0.4, 0.85, 0.55, 1.0],
    [0.95, 0.9, 0.4, 1.0],
    [0.98, 0.65, 0.3, 1.0],
    [0.95, 0.45, 0.4, 1.0],
    [0.8, 0.55, 0.45, 1.0],
];
