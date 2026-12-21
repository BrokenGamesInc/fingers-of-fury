#![doc = "The one place the front end is allowed to touch the graphics API."]
#![allow(unsafe_code, reason = "the graphics API is an FFI binding")]

use crate::colours::SKY;
use crate::corner::{Fit, box_of, fit};
use crate::glsl::{corner, fill, program};
use crate::shapes::{ROWS, Spot, ball_spot, pad_spot, row_spots};
use crate::size::whole_of;
use crate::view::{View, stood};
use miniquad::gl;

#[doc = "The board the shader draws on: its buffer, its vertex array and the window it fills."]
pub(crate) struct Draw {
    buffer: u32,
    array: u32,
    at: u32,
    tint: i32,
    fit: Fit,
}

#[doc = "The size of one box of points, in bytes."]
const BYTES: i32 = 48;

#[doc = "The number of points one box holds."]
const POINTS: i32 = 6;

#[doc = "The number of columns one row of the wall holds."]
const COLUMNS: usize = 7;

#[doc = "Builds the board the shader draws on, once per window."]
#[must_use]
pub(crate) unsafe fn opened(width: f32, height: f32) -> Draw {
    let program = unsafe { program() };
    let buffer = unsafe { buffer_of() };
    let array = unsafe { array_of() };
    let at = slot_of(unsafe { corner(program) });
    let tint = unsafe { fill(program) };
    let fit = fit(width, height);
    unsafe { view_of(width, height) };
    Draw { buffer, array, at, tint, fit }
}

#[doc = "Sets the viewport to the whole window the board is drawn in."]
unsafe fn view_of(width: f32, height: f32) {
    unsafe { gl::glViewport(0, 0, wide_of(width), tall_of(height)) };
}

#[doc = "The width of the viewport, in pixels, in the range the API holds."]
#[must_use]
const fn wide_of(wide: f32) -> i32 {
    if wide < 1.0 { 1 } else { whole_of(wide) }
}

#[doc = "The height of the viewport, in pixels, in the range the API holds."]
#[must_use]
const fn tall_of(tall: f32) -> i32 {
    if tall < 1.0 { 1 } else { whole_of(tall) }
}

#[doc = "The vertex array the corner buffer is bound to."]
#[must_use]
unsafe fn array_of() -> u32 {
    let mut held = 0;
    unsafe { gl::glGenVertexArrays(1, &raw mut held) };
    unsafe { gl::glBindVertexArray(held) };
    held
}

#[doc = "A buffer the corner points are held in."]
#[must_use]
unsafe fn buffer_of() -> u32 {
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

#[doc = "Hands one box of points to the shader, and binds its buffer."]
unsafe fn handed(board: &Draw, spot: &Spot) {
    let points = box_of(board.fit, spot);
    unsafe {
        gl::glBindVertexArray(board.array);
        gl::glBindBuffer(gl::GL_ARRAY_BUFFER, board.buffer);
        gl::glBufferData(gl::GL_ARRAY_BUFFER, BYTES, points.as_ptr().cast(), gl::GL_STREAM_DRAW);
    }
}

#[doc = "Hands the colour of one box to the shader, and draws it."]
unsafe fn shaded(board: &Draw, spot: &Spot) {
    let colour = spot.tint;
    unsafe {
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

#[doc = "Draws one box of the board."]
pub(crate) unsafe fn box_at(board: &Draw, spot: &Spot) {
    unsafe { boxed(board, spot) };
}

#[doc = "Clears the window to the sky colour, and draws the boxes of one page's text on it."]
pub(crate) unsafe fn page(board: &Draw, held: &[Spot]) {
    unsafe {
        clear();
        lines(board, held);
    }
}

#[doc = "Draws the boxes of one line of text."]
pub(crate) unsafe fn lines(board: &Draw, held: &[Spot]) {
    let mut spot = 0;
    while spot < held.len() {
        if let Some(one) = held.get(spot) {
            unsafe { boxed(board, one) };
        }
        spot += 1;
    }
}

#[doc = "Draws the boxes of one row of the wall, where a block still stands."]
unsafe fn row_held(board: &Draw, spots: &[Spot; COLUMNS], stood: [bool; COLUMNS]) {
    let mut column = 0;
    while column < COLUMNS {
        if let (true, Some(spot)) = (stood.get(column).copied().unwrap_or(false), spots.get(column))
        {
            unsafe { boxed(board, spot) };
        }
        column += 1;
    }
}

#[doc = "Draws the wall of blocks one board stands on."]
pub(crate) unsafe fn wall(board: &Draw, view: &View) {
    let stood = stood(view.wall);
    let mut row = 0;
    while row < ROWS {
        unsafe { row_held(board, &row_spots(row), stood) };
        row += 1;
    }
}

#[doc = "Draws the paddle one board puts it in."]
pub(crate) unsafe fn paddle(board: &Draw, column: i32) {
    unsafe { box_at(board, &pad_spot(column)) };
}

#[doc = "Draws the ball one board puts it over, or nothing once it has fallen."]
pub(crate) unsafe fn ball(board: &Draw, column: i32, fallen: bool) {
    if fallen {
        return;
    }
    unsafe { box_at(board, &ball_spot(column)) };
}

#[doc = "Clears the window to the sky colour."]
pub(crate) fn clear() {
    unsafe {
        gl::glClearColor(SKY[0], SKY[1], SKY[2], SKY[3]);
        gl::glClear(gl::GL_COLOR_BUFFER_BIT);
    }
}

#[doc = "Draws one frame of the board."]
pub(crate) unsafe fn frame(board: &Draw, view: &View) {
    unsafe {
        clear();
        wall(board, view);
        paddle(board, view.paddle);
        ball(board, view.ball, view.fallen);
    }
}
