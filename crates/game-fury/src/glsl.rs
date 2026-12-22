#![doc = "The shader program the board is drawn with: one stage per corner, one colour per box."]

use miniquad::gl;

#[doc = "The GLSL ES 1.00 vertex source: one float2 per corner, and the box colour on each."]
pub(crate) const VERTEX: &str = concat!(
    "attribute vec2 point;\n",
    "varying vec4 shade;\n",
    "uniform vec4 fill;\n",
    "void main() {\n",
    "    shade = fill;\n",
    "    gl_Position = vec4(point, 0.0, 1.0);\n",
    "}\n"
);

#[doc = "The GLSL ES 1.00 fragment source: the one colour every corner of a box carries."]
pub(crate) const FRAGMENT: &str = concat!(
    "precision mediump float;\n",
    "varying vec4 shade;\n",
    "void main() {\n",
    "    gl_FragColor = shade;\n",
    "}\n"
);

#[doc = "The name of the corner attribute, as the shader writes it."]
const POINT: &[u8] = b"point\0";

#[doc = "The name of the fill uniform, as the shader writes it."]
const FILL: &[u8] = b"fill\0";

#[doc = "The one program the board is drawn with: both stages, linked and in use."]
#[must_use]
pub(crate) unsafe fn program() -> u32 {
    let program = unsafe { gl::glCreateProgram() };
    unsafe {
        stage(program, gl::GL_VERTEX_SHADER, VERTEX);
        stage(program, gl::GL_FRAGMENT_SHADER, FRAGMENT);
        gl::glLinkProgram(program);
    }
    unsafe { gl::glUseProgram(program) };
    program
}

#[doc = "Compiles one stage of the program and attaches it to it."]
unsafe fn stage(program: u32, kind: u32, source: &str) {
    let shader = unsafe { gl::glCreateShader(kind) };
    unsafe { fed(shader, source) };
    unsafe {
        gl::glAttachShader(program, shader);
        gl::glDeleteShader(shader);
    }
}

#[doc = "Hands one GLSL source to the shader it compiles."]
unsafe fn fed(shader: u32, source: &str) {
    let lengths = [length_of(source)];
    let text = text_of(source);
    unsafe {
        gl::glShaderSource(shader, 1, &raw const text, lengths.as_ptr());
        gl::glCompileShader(shader);
    }
}

#[doc = "The number of bytes one GLSL source holds, as the shader call wants it."]
fn length_of(source: &str) -> i32 {
    i32::try_from(source.len()).unwrap_or(1)
}

#[doc = "The first byte of one GLSL source, as the shader call wants it."]
const fn text_of(source: &str) -> *const std::ffi::c_char {
    source.as_ptr().cast()
}

#[doc = "Where the corner buffer is bound in the program."]
#[must_use]
pub(crate) unsafe fn corner(program: u32) -> i32 {
    unsafe { gl::glGetAttribLocation(program, POINT.as_ptr().cast()) }
}

#[doc = "Where the box colour is bound in the program."]
#[must_use]
pub(crate) unsafe fn fill(program: u32) -> i32 {
    unsafe { gl::glGetUniformLocation(program, FILL.as_ptr().cast()) }
}

#[doc = "The GLSL ES 1.00 blit vertex source: the quad corner in, the texel coordinate out."]
pub(crate) const BLIT_VERTEX: &str = concat!(
    "attribute vec2 point;\n",
    "varying vec2 shade;\n",
    "void main() {\n",
    "    shade = point * 0.5 + 0.5;\n",
    "    gl_Position = vec4(point, 0.0, 1.0);\n",
    "}\n"
);

#[doc = "The GLSL ES 1.00 blit fragment source: one texel of the low-res frame, nearest."]
pub(crate) const BLIT_FRAGMENT: &str = concat!(
    "precision mediump float;\n",
    "varying vec2 shade;\n",
    "uniform sampler2D unit;\n",
    "void main() {\n",
    "    gl_FragColor = texture2D(unit, shade);\n",
    "}\n"
);

#[doc = "The name of the corner attribute of the blit, as the shader writes it."]
const BLIT_POINT: &[u8] = b"point\0";

#[doc = "The name of the texture sampler of the blit, as the shader writes it."]
const BLIT_UNIT: &[u8] = b"unit\0";

#[doc = "The program the blit is drawn with: a textured fullscreen quad."]
#[must_use]
pub(crate) unsafe fn blit_program() -> u32 {
    let program = unsafe { gl::glCreateProgram() };
    unsafe {
        stage(program, gl::GL_VERTEX_SHADER, BLIT_VERTEX);
        stage(program, gl::GL_FRAGMENT_SHADER, BLIT_FRAGMENT);
        gl::glLinkProgram(program);
    }
    program
}

#[doc = "Where the blit's corner attribute is bound in the program."]
#[must_use]
pub(crate) unsafe fn blit_corner(program: u32) -> i32 {
    unsafe { gl::glGetAttribLocation(program, BLIT_POINT.as_ptr().cast()) }
}

#[doc = "Where the blit's texture sampler is bound in the program."]
#[must_use]
pub(crate) unsafe fn blit_unit(program: u32) -> i32 {
    unsafe { gl::glGetUniformLocation(program, BLIT_UNIT.as_ptr().cast()) }
}
