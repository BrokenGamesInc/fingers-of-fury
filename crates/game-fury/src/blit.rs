#![doc = "The low-res frame a page is drawn into, and the whole-pixel blit that shows it."]
#![allow(unsafe_code, reason = "the graphics API is an FFI binding")]

use crate::draw::{array_of, buffer_of};
use miniquad::gl;

#[doc = "One low-res target: the texture and the framebuffer the page is drawn into."]
pub(crate) struct Target {
    tex: u32,
    fbo: u32,
    wide: i32,
    tall: i32,
}

impl Target {
    #[doc = "The size of the target, in pixels."]
    #[must_use]
    pub(crate) const fn size(&self) -> (i32, i32) {
        (self.wide, self.tall)
    }

    #[doc = "Binds the target, sets its viewport and clears it to the sky."]
    pub(crate) fn begin(&self) {
        unsafe {
            gl::glBindFramebuffer(gl::GL_FRAMEBUFFER, self.fbo);
            gl::glViewport(0, 0, self.wide, self.tall);
        }
        crate::draw::clear();
    }
}

#[doc = "A new target of one size, drawn into with nearest sampling."]
#[must_use]
pub(crate) unsafe fn target(wide: i32, tall: i32) -> Target {
    let tex = unsafe { texture_of(wide, tall) };
    let fbo = unsafe { frame_of(tex) };
    Target { tex, fbo, wide, tall }
}

#[doc = "Gives one target's texture and framebuffer back to the API."]
pub(crate) unsafe fn let_go(target: &Target) {
    let tex = [target.tex];
    let fbo = [target.fbo];
    unsafe {
        gl::glDeleteTextures(1, tex.as_ptr());
        gl::glDeleteFramebuffers(1, fbo.as_ptr());
    }
}

#[doc = "A texture of one size with nearest sampling on both filters."]
#[must_use]
unsafe fn texture_of(wide: i32, tall: i32) -> u32 {
    let mut tex = 0;
    unsafe { gl::glGenTextures(1, &raw mut tex) };
    unsafe {
        gl::glBindTexture(gl::GL_TEXTURE_2D, tex);
        image_of(wide, tall);
        filter_of(gl::GL_TEXTURE_MIN_FILTER);
        filter_of(gl::GL_TEXTURE_MAG_FILTER);
    }
    tex
}

#[doc = "The internal format of one RGBA image, as the texture call holds it."]
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_wrap,
    reason = "the GL enum is a small positive count the texture call holds as signed"
)]
const FORMAT: i32 = gl::GL_RGBA8 as i32;

#[doc = "Hands one empty image of the given size to the bound texture."]
unsafe fn image_of(wide: i32, tall: i32) {
    unsafe {
        gl::glTexImage2D(
            gl::GL_TEXTURE_2D,
            0,
            FORMAT,
            wide,
            tall,
            0,
            gl::GL_RGBA,
            gl::GL_UNSIGNED_BYTE,
            std::ptr::null(),
        );
    }
}

#[doc = "Nearest sampling, as the filter call holds it."]
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_wrap,
    reason = "the GL enum is a small positive count the filter call holds as signed"
)]
const NEAREST: i32 = gl::GL_NEAREST as i32;

#[doc = "Sets one sampling filter of the bound texture to nearest."]
unsafe fn filter_of(which: u32) {
    unsafe { gl::glTexParameteri(gl::GL_TEXTURE_2D, which, NEAREST) };
}

#[doc = "Binds one texture to a new framebuffer."]
#[must_use]
unsafe fn frame_of(tex: u32) -> u32 {
    let mut fbo = 0;
    unsafe { gl::glGenFramebuffers(1, &raw mut fbo) };
    unsafe {
        gl::glBindFramebuffer(gl::GL_FRAMEBUFFER, fbo);
        gl::glFramebufferTexture2D(
            gl::GL_FRAMEBUFFER,
            gl::GL_COLOR_ATTACHMENT0,
            gl::GL_TEXTURE_2D,
            tex,
            0,
        );
    }
    fbo
}

#[doc = "The blit that shows one target on the window at the largest whole-pixel scale."]
pub(crate) struct Screen {
    program: u32,
    array: u32,
    buffer: u32,
    point: u32,
    unit: i32,
}

#[doc = "The attribute index of the blit corner, as the API holds it."]
const fn slot_of(at: i32) -> u32 {
    match at {
        1 => 1,
        2 => 2,
        _ => 0,
    }
}

#[doc = "The program, buffer and sampler locations of the blit."]
#[must_use]
pub(crate) unsafe fn screen() -> Screen {
    let program = unsafe { crate::glsl::blit_program() };
    let array = unsafe { array_of() };
    let buffer = unsafe { buffer_of() };
    let point = slot_of(unsafe { crate::glsl::blit_corner(program) });
    let unit = unsafe { crate::glsl::blit_unit(program) };
    Screen { program, array, buffer, point, unit }
}

impl Screen {
    #[doc = "Shows one target centred on a window, letterboxed, at a whole-pixel scale."]
    pub(crate) fn show(&self, target: &Target, out_wide: i32, out_tall: i32) {
        let view = viewport(target.wide, target.tall, out_wide, out_tall);
        unsafe {
            gl::glBindFramebuffer(gl::GL_FRAMEBUFFER, 0);
            gl::glClearColor(0.0, 0.0, 0.0, 1.0);
            gl::glClear(gl::GL_COLOR_BUFFER_BIT);
            gl::glViewport(view.0, view.1, view.2, view.3);
        }
        unsafe { painted(self, target) }
    }
}

#[doc = "The largest whole scale the frame of one size fits in the window, centred, as x, y, wide, tall."]
#[must_use]
pub(crate) const fn viewport(
    wide: i32,
    tall: i32,
    out_wide: i32,
    out_tall: i32,
) -> (i32, i32, i32, i32) {
    let tw = if wide < 1 { 1 } else { wide };
    let th = if tall < 1 { 1 } else { tall };
    let across = out_wide / tw;
    let down = out_tall / th;
    let scale = if across < down { across } else { down };
    let scale = if scale < 1 { 1 } else { scale };
    let (w, h) = (tw * scale, th * scale);
    ((out_wide - w) / 2, (out_tall - h) / 2, w, h)
}

#[doc = "Draws the fullscreen quad that samples the target and writes it to the window."]
unsafe fn painted(screen: &Screen, target: &Target) {
    unsafe {
        gl::glBindVertexArray(screen.array);
        gl::glBindBuffer(gl::GL_ARRAY_BUFFER, screen.buffer);
        gl::glBufferData(gl::GL_ARRAY_BUFFER, QUAD, points().as_ptr().cast(), gl::GL_STREAM_DRAW);
        gl::glEnableVertexAttribArray(screen.point);
        gl::glVertexAttribPointer(screen.point, 2, gl::GL_FLOAT, 0, 0, std::ptr::null());
        gl::glUseProgram(screen.program);
        gl::glUniform1i(screen.unit, 0);
        gl::glActiveTexture(gl::GL_TEXTURE0);
        gl::glBindTexture(gl::GL_TEXTURE_2D, target.tex);
        gl::glDrawArrays(gl::GL_TRIANGLES, 0, 6);
    }
}

#[doc = "The bytes of the fullscreen quad."]
const QUAD: i32 = 48;

#[doc = "The six corners of one oversized triangle that covers the window."]
#[must_use]
const fn points() -> [f32; 12] {
    [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0, -1.0, -1.0, 3.0, -1.0, -1.0, 3.0]
}
