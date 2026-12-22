#![doc = "The one place the front end is allowed to touch the graphics API."]
#![allow(unsafe_code, reason = "the graphics API is an FFI binding")]

use crate::blit::{Screen, Target, let_go, screen, target};
use crate::colours::SKY;
use crate::corner::{Fit, box_of, fit};
use crate::frames::{Page, Res};
use crate::glsl::{corner, fill, program};
use crate::shapes::Spot;
use crate::size::whole_of;
use miniquad::gl;

#[doc = "The board the shader draws on: its program, buffer, vertex array, low-res target and the blit."]
pub(crate) struct Draw {
    program: u32,
    buffer: u32,
    array: u32,
    at: u32,
    tint: i32,
    fit: Fit,
    half: [f32; 2],
    target: Target,
    screen: Screen,
    out: (i32, i32),
}

#[doc = "The size of one box of points, in bytes."]
const BYTES: i32 = 48;

#[doc = "The number of points one box holds."]
const POINTS: i32 = 6;

impl Draw {
    #[doc = "The frame the board draws into now, and the fit that maps cells onto it."]
    #[must_use]
    pub(crate) const fn frame(&self) -> (Res, Fit) {
        let (wide, tall) = self.target.size();
        (Res { wide, tall }, self.fit)
    }
}

#[doc = "Builds the board the shader draws on, once per window."]
#[must_use]
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "the frame counts are small whole numbers the f32 holds exactly"
)]
pub(crate) unsafe fn opened(width: f32, height: f32) -> Draw {
    let program = unsafe { program() };
    let buffer = unsafe { buffer_of() };
    let array = unsafe { array_of() };
    let at = slot_of(unsafe { corner(program) });
    let tint = unsafe { fill(program) };
    let screen = unsafe { screen() };
    let res = Res::default();
    let target = unsafe { target(res.wide, res.tall) };
    let (wide, tall) = (whole_of(width), whole_of(height));
    let fit = fit(res.wide as f32, res.tall as f32);
    let half = [res.wide as f32 / 2.0, res.tall as f32 / 2.0];
    Draw { program, buffer, array, at, tint, fit, half, target, screen, out: (wide, tall) }
}

#[doc = "Fits the board to a window of a new size, keeping the low-res target it draws into."]
pub(crate) const fn resized(board: &mut Draw, width: f32, height: f32) {
    board.out = (whole_of(width), whole_of(height));
}

#[doc = "Points the low-res target at the frame one page asked for, refitting the board to it."]
#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "the frame counts are small whole numbers the f32 holds exactly"
)]
pub(crate) unsafe fn retarget(board: &mut Draw, res: Res) {
    let (wide, tall) = board.target.size();
    if res.wide == wide && res.tall == tall {
        return;
    }
    let held = std::mem::replace(&mut board.target, unsafe { target(res.wide, res.tall) });
    unsafe { let_go(&held) };
    board.fit = fit(res.wide as f32, res.tall as f32);
    board.half = [res.wide as f32 / 2.0, res.tall as f32 / 2.0];
}

#[doc = "A new vertex array, left bound."]
#[must_use]
pub(crate) unsafe fn array_of() -> u32 {
    let mut held = 0;
    unsafe { gl::glGenVertexArrays(1, &raw mut held) };
    unsafe { gl::glBindVertexArray(held) };
    held
}

#[doc = "A new buffer to hold corner points in."]
#[must_use]
pub(crate) unsafe fn buffer_of() -> u32 {
    let mut held = 0;
    unsafe { gl::glGenBuffers(1, &raw mut held) };
    held
}

#[doc = "The attribute index of the corner buffer, kept on the board."]
#[must_use]
const fn slot_of(at: i32) -> u32 {
    match at {
        1 => 1,
        2 => 2,
        _ => 0,
    }
}

#[doc = "Hands one box of points to the shader, snapped to whole pixels of the low-res frame."]
unsafe fn handed(board: &Draw, spot: &Spot) {
    let points = snapped(box_of(board.fit, spot), board.half);
    unsafe {
        gl::glBindVertexArray(board.array);
        gl::glBindBuffer(gl::GL_ARRAY_BUFFER, board.buffer);
        gl::glBufferData(gl::GL_ARRAY_BUFFER, BYTES, points.as_ptr().cast(), gl::GL_STREAM_DRAW);
    }
}

#[doc = "Snaps every clip coordinate to a whole pixel of the low-res frame, one step per axis."]
#[must_use]
const fn snapped(points: [f32; 12], half: [f32; 2]) -> [f32; 12] {
    let [wide, tall] = half;
    let [x0, y0, x1, y1, x2, y2, x3, y3, x4, y4, x5, y5] = points;
    [
        snap_of(x0, wide),
        snap_of(y0, tall),
        snap_of(x1, wide),
        snap_of(y1, tall),
        snap_of(x2, wide),
        snap_of(y2, tall),
        snap_of(x3, wide),
        snap_of(y3, tall),
        snap_of(x4, wide),
        snap_of(y4, tall),
        snap_of(x5, wide),
        snap_of(y5, tall),
    ]
}

#[doc = "One clip coordinate snapped to a whole pixel of the low-res frame."]
#[must_use]
const fn snap_of(point: f32, half: f32) -> f32 {
    (point * half).round() / half
}

#[doc = "Hands the colour of one box to the shader, and draws it."]
unsafe fn shaded(board: &Draw, spot: &Spot) {
    let colour = spot.tint;
    unsafe {
        gl::glUseProgram(board.program);
        gl::glBindVertexArray(board.array);
        gl::glEnableVertexAttribArray(board.at);
        gl::glVertexAttribPointer(board.at, 2, gl::GL_FLOAT, 0, 0, std::ptr::null());
        gl::glUniform4f(board.tint, colour[0], colour[1], colour[2], colour[3]);
        gl::glDrawArrays(gl::GL_TRIANGLES, 0, POINTS);
    }
}

#[doc = "Hands one box to the shader: its points, its colour, and the draw."]
unsafe fn boxed(board: &Draw, spot: &Spot) {
    unsafe {
        handed(board, spot);
        shaded(board, spot);
    }
}

#[doc = "Draws one page into its low-res frame, then blits that frame to the window."]
pub(crate) unsafe fn page(board: &mut Draw, held: &Page) {
    unsafe { retarget(board, held.res) };
    board.target.begin();
    for spot in held.boxes() {
        unsafe { boxed(board, &spot) };
    }
    board.screen.show(&board.target, board.out.0, board.out.1);
}

#[doc = "Clears the bound frame to the sky colour."]
pub(crate) fn clear() {
    unsafe {
        gl::glClearColor(SKY[0], SKY[1], SKY[2], SKY[3]);
        gl::glClear(gl::GL_COLOR_BUFFER_BIT);
    }
}
