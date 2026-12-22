#![doc = "The frame loop: one draw per frame, and one key or mouse press per event."]

use crate::draw::{Draw, opened, page, resized};
use crate::options::Held;
use crate::pages::Page as Where;
use crate::run::{OPEN_TALL, OPEN_WIDE, saved};
use crate::tap::Tap;
use crate::view::Spot as Point;
use crate::view::{Span, point_of};
use crate::walk;
use game_core::{Key, Lesson};
use game_save::Progress;
use miniquad::{EventHandler, KeyCode, KeyMods, MouseButton};

#[doc = "The screen the front end runs on: the menu, the pages and the lesson itself."]
#[derive(Default)]
pub(crate) struct Screen {
    pub page: Where,
    pub lesson: Lesson,
    pub board: Option<Draw>,
    pub best: Progress,
    pub held: Held,
    pub wide: f32,
    pub tall: f32,
    pub tap: Tap,
    pub quit: bool,
}

impl Screen {
    #[doc = "A screen on the menu, holding no save and the default settings."]
    #[must_use]
    pub(crate) fn new() -> Self {
        Self { wide: OPEN_WIDE, tall: OPEN_TALL, ..Self::default() }
    }

    #[doc = "The screen the front end opens on: the save and the settings kept on disk."]
    #[must_use]
    pub(crate) fn opened() -> Self {
        let held = crate::prefs::load();
        let screen = Self { best: saved(), held, ..Self::new() };
        if held.size != 0 {
            walk::resize_to(&screen);
        }
        screen
    }

    #[doc = "The screen a test opens on, holding the save it is given."]
    #[must_use]
    #[cfg(test)]
    pub(crate) fn with_save(best: Progress) -> Self {
        Self { best, ..Self::new() }
    }

    #[doc = "The page the screen shows."]
    #[must_use]
    pub(crate) const fn page(&self) -> Where {
        self.page
    }

    #[doc = "One press of the keyboard, on the page the screen shows."]
    pub(crate) fn press(&mut self, key: Key) {
        match self.page() {
            Where::Menu => walk::menu(self, key),
            Where::Levels => walk::levels(self, key),
            Where::Options => walk::options(self, key),
            Where::Credits => walk::back(self, key),
            Where::Play => walk::play(self, key),
            Where::Results => walk::results(self, key),
        }
    }

    #[doc = "The lesson the screen shows."]
    #[must_use]
    #[cfg(test)]
    pub(crate) const fn lesson(&self) -> &Lesson {
        &self.lesson
    }

    #[doc = "Takes in the size the window has now, and fits the board to it."]
    const fn sized(&mut self, wide: f32, tall: f32) {
        self.wide = wide;
        self.tall = tall;
        if let Some(board) = &mut self.board {
            resized(board, wide, tall);
        }
    }

    #[doc = "One press of a key of the window: escape walks back to the menu, a letter is a key."]
    fn keyed(&mut self, code: KeyCode) {
        if code == KeyCode::Escape {
            walk::escape(self);
        } else {
            walk::tapped(self, crate::byte_of::byte_of(code, self.held.dvorak()));
        }
    }

    #[doc = "Takes in the size the window has now, when it changed since the last frame."]
    fn synced(&mut self) {
        let (wide, tall) = miniquad::window::screen_size();
        if (wide, tall) != (self.wide, self.tall) {
            self.sized(wide, tall);
        }
    }

    #[doc = "The board the screen draws on, built the first time it is asked for."]
    fn drawn(&mut self) -> &mut Draw {
        let (wide, tall) = (self.wide, self.tall);
        self.board.get_or_insert_with(|| unsafe { opened(wide, tall) })
    }

    #[doc = "Keeps the settings, asks for the next frame, and closes the window once a press asked for it."]
    fn settled(&self) {
        if self.page == Where::Options {
            crate::prefs::store(self.held);
        }
        miniquad::window::schedule_update();
        if self.quit {
            miniquad::window::quit();
        }
    }
}

impl EventHandler for Screen {
    fn update(&mut self) {}

    fn draw(&mut self) {
        self.synced();
        let shown = walk::shown_of(self);
        let board = self.drawn();
        unsafe { page(board, &shown) };
    }

    fn resize_event(&mut self, wide: f32, tall: f32) {
        self.sized(wide, tall);
        self.settled();
    }

    fn key_down_event(&mut self, code: KeyCode, _mods: KeyMods, repeat: bool) {
        if !repeat {
            self.keyed(code);
            self.settled();
        }
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        if button != MouseButton::Left {
            return;
        }
        let board = self.drawn();
        let (res, fit) = board.frame();
        let span = Span { wide: self.wide, tall: self.tall };
        let (across, high) = point_of(Point { x, y }, span, res, fit);
        walk::click(self, across, high);
        self.settled();
    }
}
