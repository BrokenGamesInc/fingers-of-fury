use crate::gpu::Gpu;
use crate::keys::key_of;
use crate::sound::Speaker;
use crate::view::{Feel, Quiet, Shown, draw};
use game_core::{Cue, Game, Habits, Item, Key, Past};
use game_save::{Progress, load, path};
use miniquad::{EventHandler, KeyCode, KeyMods, date, window};
use std::path::Path;
use std::time::Duration;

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

fn today() -> u32 {
    let days = std::time::UNIX_EPOCH.elapsed().map_or(0, |since| since.as_secs() / 86_400);
    u32::try_from(days).unwrap_or(0)
}

fn past_of(progress: &Progress) -> Past {
    let (stars, learned) = (progress.stars.clone(), progress.learned.clone());
    let habits = Habits::of_row(&progress.habits);
    Past { stars, learned, habits, seat: progress.seat, warmed: progress.warmed }
}

impl App {
    pub(crate) fn new() -> Self {
        let (progress, unread) = load(&path(), Path::new("save.txt"));
        let game = Game::returning(seed(), past_of(&progress)).on_day(today());
        let feel = Feel { quiet: Quiet::of_row(&progress.off), ..Feel::default() };
        Self::holding(Shown { game, feel, progress, unsaved: false, unread, stayed: false })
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
            self.speaker.play(cue, self.shown.pitch());
            self.shown.react(cue);
        }
        if self.shown.keep() {
            self.shown.save(&path());
        }
    }

    fn switch(&mut self, code: KeyCode) {
        self.shown.feel.quiet.muted ^= code == KeyCode::F2;
        if code == KeyCode::F3 {
            self.shown.feel.turn_calm();
        }
    }

    fn leaving(&mut self, code: KeyCode) {
        if code == KeyCode::Escape {
            self.shown.store(&path());
        }
    }

    #[doc = "Does what a line of the main menu asks of the window."]
    fn serve(&mut self, item: Item) {
        match item {
            Item::Sound => self.shown.feel.quiet.muted = !self.shown.feel.quiet.muted,
            Item::Screen => self.resize(),
            Item::Exit => self.close(),
            _ => {}
        }
    }

    fn resize(&mut self) {
        self.shown.feel.wide = !self.shown.feel.wide;
        window::set_fullscreen(self.shown.feel.wide);
    }

    fn close(&mut self) {
        if self.shown.leave(&path()) {
            window::quit();
        }
    }

    fn press(&mut self, key: Key) {
        if self.shown.game.renews(key) && !self.shown.renew(&path()) {
            return;
        }
        if let Some(item) = self.shown.game.chosen(key) {
            self.serve(item);
        }
        let cue = self.shown.game.press(key);
        self.heard(cue);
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
        if repeat || (code == KeyCode::Enter && self.shown.thumbs()) {
            return;
        }
        self.switch(code);
        self.leaving(code);
        if let Some(key) = key_of(code) {
            self.press(key);
        }
    }

    fn key_up_event(&mut self, code: KeyCode, _mods: KeyMods) {
        if let Some(key) = key_of(code) {
            self.shown.game.release(key);
        }
    }

    fn window_minimized_event(&mut self) {
        self.shown.feel.away = true;
        self.shown.game.hold();
    }

    fn window_restored_event(&mut self) {
        self.shown.feel.away = false;
    }

    fn quit_requested_event(&mut self) {
        if !self.shown.leave(&path()) {
            window::cancel_quit();
        }
    }
}
