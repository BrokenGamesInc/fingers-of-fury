#![doc = "The maze chase."]

mod grid;
mod guide;
mod movers;
mod play;
mod routes;
mod spirits;
mod typed;

use crate::Mode;
use crate::codes::{Coded, fresh};
use crate::run::Run;

pub use grid::{Grid, HIGH, LONG};
pub use movers::{Cell, Mover, WAYS};
pub use spirits::{Habit, Spirit};

const READY_MS: u32 = 1_500;
const PEACH_MS: u32 = 10_000;

#[doc = "The maze chase: gather every lamp while the spirits hunt."]
#[derive(Debug, Clone, Default)]
pub struct Maze {
    #[doc = "Walls, lamps and lanterns."]
    pub grid: Grid,
    #[doc = "The hero."]
    pub hero: Mover,
    #[doc = "The spirits."]
    pub spirits: Vec<Spirit>,
    #[doc = "The codes that turn the hero up, right, down and left."]
    pub turns: [Vec<u8>; 4],
    #[doc = "The keys typed of a code."]
    pub typed: Vec<u8>,
    #[doc = "The way the hero turns as soon as there is an opening."]
    pub next: Option<usize>,
    #[doc = "Milliseconds the spirits stay afraid."]
    pub power: u32,
    #[doc = "Milliseconds before anything moves."]
    pub ready: u32,
    #[doc = "True once enough lamps are gathered: the house of the spirits is now the way out."]
    pub gate: bool,
    #[doc = "Milliseconds the bonus peach stays."]
    pub peach: u32,
    caught: u32,
    lamps: usize,
    served: bool,
    clock: u32,
    relight: u32,
    owed: u32,
    share: i32,
    #[doc = "Spirits walk on one step in so many."]
    slow: i32,
    patient: bool,
}

#[doc = "How long the code of a turn is: long enough that some keys of the level are wrong."]
fn length_of(run: &Run) -> i32 {
    match run.keys().len() {
        ..=2 => 3,
        3..=4 => 2,
        _ => 1,
    }
}

impl Maze {
    pub(crate) fn new(run: &mut Run) -> Self {
        let grid = Grid::new(run);
        let (hero, spirits) = (Mover::at(grid.start()), spirits::crowd(run, &grid));
        let (ready, patient, slow) = (READY_MS, run.mode == Mode::Spar, length_of(run));
        let (lamps, share) = (grid.lamps(), spirits::share(run.grade()) * 2 / (1 + slow));
        let mut maze =
            Self { grid, hero, spirits, ready, lamps, share, slow, patient, ..Self::default() };
        (0..WAYS.len()).for_each(|way| maze.retitle(way, run));
        maze
    }

    #[doc = "Gives a turn a new code, unlike every other one in sight."]
    fn retitle(&mut self, way: usize, run: &mut Run) {
        let length = usize::try_from(length_of(run)).unwrap_or(1);
        let others = self.codes().into_iter().enumerate().filter(|(held, _)| *held != way);
        let others: Vec<Vec<u8>> = others.map(|(_, code)| code).collect();
        let code = fresh(run, length, &others);
        if let Some(turn) = self.turns.get_mut(way) {
            *turn = code;
        }
    }
}
