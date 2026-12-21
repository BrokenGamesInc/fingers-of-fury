#![doc = "The frame loop: one draw per frame, and one key press per event."]

use crate::draw::{Draw, frame, lines, opened, page};
use crate::hud::{Show, lesson_lines, menu_lines, play_lines, show_of};
use crate::save::{Progress, path, read, write};
use crate::text::{Line, pixels_of};
use crate::view::view_of;
use game_core::{Key, Lesson, LessonId, key_of_byte, on};
use miniquad::{EventHandler, KeyCode, KeyMods};

#[doc = "The byte the keyboard sends to quit the window."]
const QUIT: u8 = 0x78;

#[doc = "The width the window opens at, before the first resize."]
const OPEN_WIDE: f32 = 960.0;

#[doc = "The height the window opens at, before the first resize."]
const OPEN_TALL: f32 = 600.0;

#[doc = "The screen the front end runs on: the menu, the lessons and the lesson itself."]
#[derive(Default)]
pub(crate) struct Screen {
    page: Page,
    lesson: Lesson,
    board: Option<Draw>,
    best: Progress,
    wide: f32,
    tall: f32,
}

#[doc = "Which page of the front end the screen shows."]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Page {
    #[doc = "The opening menu."]
    #[default]
    Menu,
    #[doc = "The list of lessons to choose from."]
    Lessons,
    #[doc = "One lesson, being played."]
    Play,
}

impl Screen {
    #[doc = "The screen the front end opens on, at the size the window opens at."]
    #[must_use]
    pub(crate) fn new() -> Self {
        Self {
            page: Page::Menu,
            lesson: Lesson::new(),
            board: None,
            best: read(path()).unwrap_or_default(),
            wide: OPEN_WIDE,
            tall: OPEN_TALL,
        }
    }

    #[doc = "The page the screen shows."]
    #[must_use]
    pub(crate) const fn page(&self) -> Page {
        self.page
    }

    #[doc = "One press of the keyboard, on the page the screen shows."]
    pub(crate) fn press(&mut self, key: Key) {
        match self.page() {
            Page::Menu => self.menu(key),
            Page::Lessons => self.lessons(key),
            Page::Play => self.play(key),
        }
    }

    #[doc = "A press of a key on the menu page."]
    fn menu(&mut self, key: Key) {
        match key {
            Key::S => self.page = Page::Lessons,
            Key::C => self.open(self.best.lesson),
            _ => {}
        }
    }

    #[doc = "A press of a key on the lessons page."]
    fn lessons(&mut self, key: Key) {
        match key {
            Key::H => self.open(LessonId::HomeKeys),
            Key::T => self.open(LessonId::TopRow),
            Key::B => self.open(LessonId::Last),
            Key::M => self.page = Page::Menu,
            _ => {}
        }
    }

    #[doc = "A press of a key on the play page."]
    fn play(&mut self, key: Key) {
        self.lesson.tap(key);
        if self.lesson.done() {
            self.kept();
            self.page = Page::Menu;
        }
    }

    #[doc = "Opens one lesson on the play page, on its first step."]
    #[expect(clippy::missing_const_for_fn, reason = "the lesson field is set on the way in")]
    fn open(&mut self, id: LessonId) {
        self.lesson = on(id);
        self.page = Page::Play;
    }

    #[doc = "Keeps the best score a save reached when the lesson just played passed it."]
    fn kept(&mut self) {
        if !self.lesson.passed() {
            return;
        }
        let score = self.lesson.run.best_streak();
        self.best.score = self.best.better(score);
        write(path(), self.best).ok();
    }

    #[doc = "The lesson the screen shows."]
    #[must_use]
    pub(crate) const fn lesson(&self) -> &Lesson {
        &self.lesson
    }

    #[doc = "What the screen's pages show: the score a save reached and its lesson."]
    #[must_use]
    pub(crate) const fn show(&self) -> Show {
        show_of(self.best.score, self.best.lesson)
    }

    #[doc = "The board the screen draws on, built the first time it is asked for."]
    fn drawn(&mut self) -> &mut Draw {
        let wide = self.wide;
        let tall = self.tall;
        self.board.get_or_insert_with(unsafe { || opened(wide, tall) })
    }

    #[doc = "Draws one frame of the menu page."]
    fn draw_menu(&mut self) {
        let held = pixels_of_lines(menu_lines(self.show()));
        let board = self.drawn();
        unsafe { page(board, &held) };
    }

    #[doc = "Draws one frame of the lessons page."]
    fn draw_lessons(&mut self) {
        let held = pixels_of_lines(lesson_lines(self.show()));
        let board = self.drawn();
        unsafe { page(board, &held) };
    }

    #[doc = "Draws one frame of the play page."]
    fn draw_play(&mut self) {
        let view = view_of(self.lesson());
        let held = pixels_of_lines(play_lines(self.lesson()));
        let board = self.drawn();
        unsafe { frame(board, &view) };
        unsafe { lines(board, &held) };
    }
}

impl EventHandler for Screen {
    fn update(&mut self) {}

    fn draw(&mut self) {
        match self.page() {
            Page::Menu => self.draw_menu(),
            Page::Lessons => self.draw_lessons(),
            Page::Play => self.draw_play(),
        }
    }

    fn resize_event(&mut self, wide: f32, tall: f32) {
        self.wide = wide;
        self.tall = tall;
        self.board = None;
    }

    fn key_down_event(&mut self, code: KeyCode, _mods: KeyMods, _repeat: bool) {
        let pressed = crate::byte_of::byte_of(code);
        if pressed == Some(QUIT) {
            miniquad::window::quit();
            return;
        }
        if let Some(key) = key_of_byte(pressed.unwrap_or_default()) {
            self.press(key);
        }
    }
}

#[doc = "The boxes every line of the page's text sits in."]
#[must_use]
fn pixels_of_lines(lines: Vec<Line>) -> Vec<crate::shapes::Spot> {
    let mut held = Vec::new();
    for line in lines {
        held.extend(pixels_of(&line));
    }
    held
}
