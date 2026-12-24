use crate::maze::Maze;
use crate::pool::Plan;
use crate::raid::Raid;
use crate::ring::{next, place};
use crate::run::Run;
use crate::wall::Wall;
use crate::{Cue, FURY, Key, Tally};

#[doc = "The games a player can pick, in the order of the menu."]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Cabinet {
    #[doc = "Attackers from both sides."]
    #[default]
    Fight,
    #[doc = "A ball and a wall of bricks."]
    Wall,
    #[doc = "Raiders marching down the sky."]
    Raid,
    #[doc = "Lamps and spirits in a maze."]
    Maze,
}

impl Cabinet {
    #[doc = "Every game."]
    pub const ALL: [Self; 4] = [Self::Fight, Self::Wall, Self::Raid, Self::Maze];

    #[doc = "Its place on the menu, from 0."]
    #[must_use]
    pub fn number(self) -> usize {
        place(&Self::ALL, &self)
    }

    pub(crate) fn turned(self, by: isize) -> Self {
        next(&Self::ALL, self, by)
    }
}

pub(crate) trait Rules {
    fn press(&mut self, key: u8, run: &mut Run) -> Option<Cue>;
    fn tick(&mut self, ms: u32, run: &mut Run) -> Option<Cue>;
    fn unleash(&mut self, run: &mut Run);
    fn cleared(&self) -> bool;
    fn wanted(&self) -> Option<u8>;
    #[doc = "The last key of a code half typed, when nothing pays for waiting with the next one."]
    fn midway(&self) -> Option<u8> {
        None
    }
}

#[doc = "The board of one mini game."]
#[derive(Debug, Clone)]
pub enum Board {
    #[doc = "The ball and the bricks."]
    Wall(Wall),
    #[doc = "The raiders and the hero under them."]
    Raid(Raid),
    #[doc = "The maze and the spirits in it."]
    Maze(Maze),
}

impl Board {
    fn new(cabinet: Cabinet, run: &mut Run) -> Self {
        match cabinet {
            Cabinet::Fight | Cabinet::Wall => Self::Wall(Wall::new(run)),
            Cabinet::Raid => Self::Raid(Raid::new(run)),
            Cabinet::Maze => Self::Maze(Maze::new(run)),
        }
    }

    fn rules(&mut self) -> &mut dyn Rules {
        match self {
            Self::Wall(wall) => wall,
            Self::Raid(raid) => raid,
            Self::Maze(maze) => maze,
        }
    }

    fn seen(&self) -> &dyn Rules {
        match self {
            Self::Wall(wall) => wall,
            Self::Raid(raid) => raid,
            Self::Maze(maze) => maze,
        }
    }
}

#[doc = "A mini game being played."]
#[derive(Debug, Clone)]
pub struct Arcade {
    #[doc = "Which game it is."]
    pub cabinet: Cabinet,
    #[doc = "Level, score and lives."]
    pub run: Run,
    #[doc = "What is on the board."]
    pub board: Board,
}

impl Arcade {
    pub(crate) fn new(cabinet: Cabinet, plan: Plan, seed: u64) -> Self {
        let mut run = Run::new(plan, seed);
        let board = Board::new(cabinet, &mut run);
        Self { cabinet, run, board }
    }

    #[doc = "The key to press now, or none while there is nothing to type."]
    #[must_use]
    pub fn wanted(&self) -> Option<u8> {
        self.board.seen().wanted().filter(|_| self.run.card.is_none())
    }

    #[doc = "The save slot of its first level, the levels beaten and the presses made."]
    pub(crate) fn standing(&self) -> (usize, u32, &Tally) {
        let run = &self.run;
        let beaten = run.stage + u32::from(run.champion);
        (self.cabinet.slot(run.lesson), beaten, &run.record.tally)
    }

    pub(crate) fn midway(&self) -> Option<u8> {
        self.board.seen().midway()
    }

    pub(crate) fn press(&mut self, key: Key) -> Option<Cue> {
        if self.run.card.is_some() {
            self.run.skip_title(key);
            return None;
        }
        self.play(key)
    }

    fn play(&mut self, key: Key) -> Option<Cue> {
        match key {
            Key::Letter(letter) => self.board.rules().press(letter, &mut self.run),
            Key::Space => self.unleash(),
            _ => None,
        }
    }

    fn unleash(&mut self) -> Option<Cue> {
        if self.run.record.fury < FURY {
            return None;
        }
        self.board.rules().unleash(&mut self.run);
        self.run.record.fury = 0;
        Some(Cue::Fury)
    }

    pub(crate) fn tick(&mut self, ms: u32) -> Option<Cue> {
        self.run.fade(ms, self.wanted().is_some());
        if self.run.titled(ms) {
            return None;
        }
        let cue = self.board.rules().tick(ms, &mut self.run);
        self.close().or(cue)
    }

    fn close(&mut self) -> Option<Cue> {
        if self.run.over() || !self.board.seen().cleared() {
            return None;
        }
        self.run.next_wave();
        if !self.run.over() {
            self.board = Board::new(self.cabinet, &mut self.run);
        }
        Some(Cue::Clear)
    }
}
