#![doc = "The frame loop: one draw per frame, and one key or mouse press per event."]

use crate::draw::{Draw, frame, lines, opened};
use crate::frames::{Page, page_on};
use crate::keep::Save;
use crate::options::Held;
use crate::pages::Page as Where;
use crate::run::{fresh, opened_at, saved};
use crate::save::Progress;
use crate::view::Spot as Point;
use crate::view::{Span, point_of, view_of};
use crate::walk;
use game_core::{Key, Lesson};
use miniquad::{EventHandler, KeyCode, KeyMods, MouseButton};

#[doc = "The byte the keyboard sends to quit the window."]
const QUIT: u8 = 0x78;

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
}

impl Screen {
    #[doc = "The screen the front end opens on, at the size the window opens at."]
    #[must_use]
    pub(crate) fn new() -> Self {
        let (lesson, board, held) = fresh();
        let (wide, tall) = opened_at();
        let best = saved();
        Self { page: Where::Menu, lesson, board, best, held: held.with_size(0), wide, tall }
    }

    #[doc = "The screen a test opens on, holding the save it is given."]
    #[must_use]
    #[cfg(test)]
    pub(crate) fn with_save(best: Progress) -> Self {
        let mut held = Self::new();
        held.best = best;
        held
    }

    #[doc = "The page the screen shows."]
    #[must_use]
    pub(crate) const fn page(&self) -> Where {
        self.page
    }

    #[doc = "The save the screen's pages are drawn over."]
    #[must_use]
    pub(crate) const fn save(&self) -> Save {
        Save { found: self.best.found, lesson: self.best.lesson, score: self.best.score }
    }

    #[doc = "One press of the keyboard, on the page the screen shows."]
    pub(crate) fn press(&mut self, key: Key) {
        match self.page() {
            Where::Menu => walk::menu(self, key),
            Where::Levels => walk::levels(self, key),
            Where::Options => walk::options(self, key),
            Where::Credits => walk::credits(self, key),
            Where::Play => walk::play(self, key),
        }
    }

    #[doc = "The lesson the screen shows."]
    #[must_use]
    pub(crate) const fn lesson(&self) -> &Lesson {
        &self.lesson
    }

    #[doc = "The board the screen draws on, built the first time it is asked for."]
    fn drawn(&mut self) -> &mut Draw {
        let wide = self.wide;
        let tall = self.tall;
        self.board.get_or_insert_with(unsafe { || opened(wide, tall) })
    }

    #[doc = "Draws one frame of a page that stands on its own text."]
    fn draw_page(&mut self, page: &Page) {
        let board = self.drawn();
        unsafe { page_on(board, page) };
    }

    #[doc = "Draws one frame of the play page."]
    fn draw_play(&mut self) {
        let view = view_of(self.lesson());
        let boxes = crate::walk::play_lines(self);
        let board = self.drawn();
        unsafe { frame(board, &view) };
        unsafe { lines(board, &boxes) };
    }
}

impl EventHandler for Screen {
    fn update(&mut self) {}

    fn draw(&mut self) {
        match self.page() {
            Where::Play => self.draw_play(),
            _ => self.draw_page(&walk::shown_of(self)),
        }
    }

    fn resize_event(&mut self, wide: f32, tall: f32) {
        self.wide = wide;
        self.tall = tall;
        self.board = None;
    }

    fn key_down_event(&mut self, code: KeyCode, _mods: KeyMods, _repeat: bool) {
        let dvorak = self.held.layout == 1;
        let pressed = crate::byte_of::byte_of(code, dvorak);
        if pressed == Some(QUIT) {
            miniquad::window::quit();
            return;
        }
        walk::tapped(self, pressed);
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        if button != MouseButton::Left {
            return;
        }
        let spot = Point { x, y };
        let span = Span { wide: self.wide, tall: self.tall };
        let (across, high) = point_of(spot, span);
        walk::click(self, across, high);
    }
}
