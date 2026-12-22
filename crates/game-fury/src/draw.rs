#![doc = "The one place the front end is allowed to touch the graphics API."]
#![allow(unsafe_code, reason = "the graphics API is an FFI binding")]

use crate::colours::SKY;
use crate::corner::{Fit, box_of, fit};
use crate::frames::Page;
use crate::glsl::{corner, fill, program};
use crate::shapes::Spot;
use crate::size::whole_of;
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

#[doc = "Fits the board to a window of a new size, keeping every GL object it already holds."]
pub(crate) unsafe fn resized(board: &mut Draw, width: f32, height: f32) {
    board.fit = fit(width, height);
    unsafe { view_of(width, height) };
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

#[doc = "Clears the window to the sky colour, then draws every box of one page."]
pub(crate) unsafe fn page(board: &Draw, held: &Page) {
    clear();
    for spot in held.boxes() {
        unsafe { boxed(board, &spot) };
    }
}

#[doc = "Clears the window to the sky colour."]
pub(crate) fn clear() {
    unsafe {
        gl::glClearColor(SKY[0], SKY[1], SKY[2], SKY[3]);
        gl::glClear(gl::GL_COLOR_BUFFER_BIT);
    }
}
