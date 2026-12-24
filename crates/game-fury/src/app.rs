use crate::gpu::Gpu;
use crate::keys::key_of;
use crate::sound::Speaker;
use crate::view::{Feel, Shown, draw};
use game_core::{Cue, Game, Habits, Item, Key, Past};
use game_save::{Progress, path, read};
use miniquad::{EventHandler, KeyCode, KeyMods, date, window};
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

fn past_of(progress: &Progress) -> Past {
    let (stars, habits) = (progress.stars.clone(), Habits::of_row(&progress.habits));
    Past { stars, learned: progress.learned.clone(), habits, seat: progress.seat }
}

impl App {
    pub(crate) fn new() -> Self {
        let progress = read(&path()).unwrap_or_default();
        let game = Game::returning(seed(), past_of(&progress));
        Self::holding(Shown { game, feel: Feel::default(), progress, unsaved: false })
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

    fn leaving(&mut self, code: KeyCode) {
        if code == KeyCode::Escape {
            self.shown.store(&path());
        }
    }

    #[doc = "Does what a line of the main menu asks of the window."]
    fn serve(&mut self, item: Item) {
        match item {
            Item::Sound => self.shown.feel.muted = !self.shown.feel.muted,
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
        self.shown.store(&path());
        window::quit();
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
        self.shown.feel.muted ^= code == KeyCode::F2;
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
    }

    fn window_restored_event(&mut self) {
        self.shown.feel.away = false;
    }

    fn quit_requested_event(&mut self) {
        self.shown.store(&path());
    }
}
