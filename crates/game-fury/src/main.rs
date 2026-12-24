#![forbid(unsafe_code)]
#![cfg_attr(not(any(test, debug_assertions)), windows_subsystem = "windows")]
#![doc = "The window front end: frames, keys, sound and drawing over the lesson logic."]

mod app;
mod art;
mod bosses;
mod canvas;
mod font;
mod gpu;
mod haunts;
mod icons;
mod keys;
mod palette;
mod raiders;
mod react;
mod sound;
mod synth;
mod text;
mod view;

#[cfg(test)]
mod tests;

use miniquad::conf::Conf;

fn conf() -> Conf {
    Conf {
        window_title: "Finger of Fury".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        ..Default::default()
    }
}

fn main() {
    miniquad::start(conf(), || Box::new(app::App::new()));
}
