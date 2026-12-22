#![doc = "The real-time front end: a window, a frame loop and key events over the lesson logic."]
#![allow(unsafe_code, reason = "the graphics API is an FFI binding")]
#![doc = "Every module here is safe to read on its own; only draw.rs and blit.rs touch the API."]

mod blit;
mod bricks;
mod byte_of;
mod cheer;
mod colours;
mod corner;
mod counts;
mod draw;
mod drill;
mod dvorak;
mod figures;
mod fingers;
mod flash;
mod font;
mod frames;
mod glsl;
mod glyphs;
mod hud;
mod keyboard;
mod list;
mod loop_run;
mod menu;
mod ninja;
mod options;
mod page;
mod pages;
mod play;
mod prefs;
mod qwerty;
mod run;
mod scene;
mod scenery;
mod shapes;
mod size;
mod sprites;
mod tap;
mod text;
mod view;
mod walk;

#[cfg(test)]
mod blit_tests;
#[cfg(test)]
mod byte_of_tests;
#[cfg(test)]
mod corner_tests;
#[cfg(test)]
mod counts_tests;
#[cfg(test)]
mod feel_tests;
#[cfg(test)]
mod glyphs_tests;
#[cfg(test)]
mod inside_tests;
#[cfg(test)]
mod loop_run_lesson_tests;
#[cfg(test)]
mod loop_run_tests;
#[cfg(test)]
mod mouse_tests;
#[cfg(test)]
mod pages_tests;
#[cfg(test)]
mod play_tests;
#[cfg(test)]
mod prefs_tests;
#[cfg(test)]
mod results_tests;
#[cfg(test)]
mod shapes_tests;
#[cfg(test)]
mod size_tests;
#[cfg(test)]
mod sprites_tests;
#[cfg(test)]
mod text_tests;
#[cfg(test)]
mod view_tests;

use miniquad::conf::Conf;

#[doc = "The width of the window the front end opens."]
const WIDTH: i32 = 960;

#[doc = "The height of the window the front end opens."]
const HEIGHT: i32 = 600;

#[doc = "The window the front end opens: the title, its size and its scale."]
#[must_use]
fn conf() -> Conf {
    Conf {
        window_title: "Finger of Fury".to_owned(),
        window_width: WIDTH,
        window_height: HEIGHT,
        high_dpi: true,
        platform: miniquad::conf::Platform { blocking_event_loop: true, ..Default::default() },
        ..Default::default()
    }
}

#[doc = "Opens the window and runs the frame loop until it closes."]
fn main() {
    miniquad::start(conf(), || Box::new(loop_run::Screen::opened()));
}
