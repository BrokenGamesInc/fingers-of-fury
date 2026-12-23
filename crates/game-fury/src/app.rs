use crate::gpu::Gpu;
use crate::sound::Speaker;
use crate::view::{Feel, Shown, draw};
use game_core::{Cue, Game, Key, WORLD};
use game_save::{path, read, write};
use miniquad::{EventHandler, KeyCode, KeyMods, date, window};
use std::time::Duration;

const LETTERS: [KeyCode; 26] = [
    KeyCode::A,
    KeyCode::B,
    KeyCode::C,
    KeyCode::D,
    KeyCode::E,
    KeyCode::F,
    KeyCode::G,
    KeyCode::H,
    KeyCode::I,
    KeyCode::J,
    KeyCode::K,
    KeyCode::L,
    KeyCode::M,
    KeyCode::N,
    KeyCode::O,
    KeyCode::P,
    KeyCode::Q,
    KeyCode::R,
    KeyCode::S,
    KeyCode::T,
    KeyCode::U,
    KeyCode::V,
    KeyCode::W,
    KeyCode::X,
    KeyCode::Y,
    KeyCode::Z,
];

pub(crate) fn key_of(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::Space => Some(Key::Space),
        KeyCode::Escape => Some(Key::Escape),
        KeyCode::Tab => Some(Key::Tab),
        _ => letter(code).or_else(|| mark(code)).or_else(|| arrow(code)),
    }
}

fn letter(code: KeyCode) -> Option<Key> {
    (b'A'..).zip(LETTERS).find(|(_, held)| *held == code).map(|(at, _)| Key::Letter(at))
}

fn mark(code: KeyCode) -> Option<Key> {
    let marks = [
        (KeyCode::Semicolon, b';'),
        (KeyCode::Comma, b','),
        (KeyCode::Period, b'.'),
        (KeyCode::Slash, b'/'),
    ];
    marks.iter().find(|(held, _)| *held == code).map(|(_, at)| Key::Letter(*at))
}

fn arrow(code: KeyCode) -> Option<Key> {
    let column = isize::try_from(WORLD).unwrap_or(1);
    let arrows =
        [(KeyCode::Up, -1), (KeyCode::Down, 1), (KeyCode::Left, -column), (KeyCode::Right, column)];
    arrows.iter().find(|(held, _)| *held == code).map(|(_, by)| Key::Move(*by))
}

pub(crate) struct App {
    shown: Shown,
    gpu: Option<Gpu>,
    speaker: Speaker,
    then: f64,
    owed: Duration,
}

fn seed() -> u64 {
    let millis = std::time::UNIX_EPOCH.elapsed().map_or(1, |since| since.as_millis());
    u64::try_from(millis).unwrap_or(1)
}

impl App {
    pub(crate) fn new() -> Self {
        let progress = read(&path()).unwrap_or_default();
        let game = Game::new(seed(), progress.unlocked);
        Self::holding(Shown { game, feel: Feel::default(), progress })
    }

    fn holding(shown: Shown) -> Self {
        Self {
            shown,
            gpu: Gpu::new(),
            speaker: Speaker::new(),
            then: date::now(),
            owed: Duration::ZERO,
        }
    }

    fn heard(&mut self, cue: Option<Cue>) {
        if let Some(cue) = cue {
            self.speaker.play(cue, self.shown.step());
            self.shown.react(cue);
        }
        if self.shown.keep() {
            write(&path(), &self.shown.progress).ok();
        }
    }

    fn leaving(&mut self, code: KeyCode) {
        if code == KeyCode::Escape && self.shown.bank() {
            write(&path(), &self.shown.progress).ok();
        }
    }

    fn advance(&mut self, ms: u32) {
        let cue = self.shown.advance(ms);
        self.heard(cue);
    }

    fn elapsed(&mut self) -> u32 {
        let now = date::now();
        let since = Duration::from_secs_f64((now - self.then).clamp(0.0, 0.1));
        self.then = now;
        self.owed += since;
        let ms = self.owed.as_millis();
        self.owed -= Duration::from_millis(u64::try_from(ms).unwrap_or(0));
        u32::try_from(ms).unwrap_or(0)
    }
}

impl EventHandler for App {
    fn update(&mut self) {
        let ms = self.elapsed();
        self.advance(ms);
    }

    fn draw(&mut self) {
        let canvas = draw(&self.shown);
        match &mut self.gpu {
            Some(gpu) => gpu.show(&canvas),
            None => window::quit(),
        }
    }

    fn key_down_event(&mut self, code: KeyCode, _mods: KeyMods, repeat: bool) {
        if repeat {
            return;
        }
        self.speaker.muted ^= code == KeyCode::F2;
        self.leaving(code);
        let cue = key_of(code).and_then(|key| self.shown.game.press(key));
        self.heard(cue);
    }

    fn key_up_event(&mut self, code: KeyCode, _mods: KeyMods) {
        if let Some(key) = key_of(code) {
            self.shown.game.release(key);
        }
    }
}
