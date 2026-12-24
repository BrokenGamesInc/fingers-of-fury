use super::{BOARD, HALF, Wall};
use crate::data::{clean, finger_of};
use crate::run::Run;

#[doc = "The codes on the floor. Each lane belongs to one finger, and its code starts with a key of that finger."]
#[derive(Debug, Clone, Default)]
pub struct Lanes {
    #[doc = "The code of each lane, from the left."]
    pub codes: Vec<Vec<u8>>,
    #[doc = "The lane being typed and how many of its keys are done."]
    pub typing: Option<(usize, usize)>,
}

#[doc = "How many keys the code of a lane has. A run made to measure needs the second one to ask for its keys in any lane."]
pub(super) fn code_length(run: &Run) -> usize {
    if run.grade() > 4 || run.lean.practice() { 2 } else { 1 }
}

#[doc = "How fast a fresh ball flies, in pixels a second: slower when its lane has more keys to type."]
pub(super) fn pace(run: &Run) -> i32 {
    let grade = run.grade();
    match code_length(run) {
        1 => 112 + 5 * grade,
        _ if grade > 5 => 74 + 3 * (grade - 5),
        _ => 74,
    }
}

#[doc = "How long before a landing its lane lights up, in milliseconds."]
pub(super) fn sight(run: &Run) -> u32 {
    if code_length(run) == 1 { 1_300 } else { 2_400 }
}

fn fingers(keys: &[u8]) -> Vec<u8> {
    (0..8).filter(|finger| keys.iter().any(|key| finger_of(*key) == *finger)).collect()
}

fn first_key(finger: u8, run: &mut Run) -> u8 {
    let mine = |key: &u8| finger_of(*key) == finger;
    let all: Vec<u8> = run.keys().into_iter().filter(mine).collect();
    let fresh: Vec<u8> = run.pool().hot.into_iter().filter(mine).collect();
    let favoured = !fresh.is_empty() && run.rng.below(2) == 0;
    run.rng.pick(if favoured { &fresh } else { &all })
}

fn word_of(first: u8, length: usize, run: &mut Run) -> Option<Vec<u8>> {
    let mut words = run.pool().words(length);
    words.retain(|word| word.first() == Some(&first));
    let chosen = !words.is_empty() && run.rng.below(2) == 0;
    chosen.then(|| run.rng.pick(&words).to_vec())
}

fn code_of(finger: u8, run: &mut Run) -> Vec<u8> {
    let (first, length, pool) = (first_key(finger, run), code_length(run), run.pool());
    if let Some(word) = word_of(first, length, run) {
        return word;
    }
    let mut code = vec![first];
    code.extend((1..length).map(|_| pool.follow(Some(first), &mut run.rng)));
    if clean(&code) { code } else { vec![first] }
}

impl Lanes {
    pub(super) fn deal(run: &mut Run) -> Self {
        let fingers = fingers(&run.keys());
        let codes = fingers.into_iter().map(|finger| code_of(finger, run)).collect();
        Self { codes, typing: None }
    }

    pub(super) fn redeal(&mut self, lane: usize, run: &mut Run) {
        self.typing = None;
        let Some(code) = self.codes.get_mut(lane) else { return };
        let finger = code.first().map_or(0, |key| finger_of(*key));
        *code = code_of(finger, run);
    }

    pub(super) fn next_of(&self, lane: usize) -> Option<u8> {
        let done = self.typing.filter(|(held, _)| *held == lane).map_or(0, |(_, done)| done);
        self.codes.get(lane)?.get(done).copied()
    }

    pub(super) fn started_by(&self, key: u8) -> Option<usize> {
        self.codes.iter().position(|code| code.first() == Some(&key))
    }

    #[doc = "Takes the next key of a lane and says whether that was the last one."]
    pub(super) fn advance(&mut self, lane: usize) -> bool {
        let done = self.typing.filter(|(held, _)| *held == lane).map_or(0, |(_, done)| done) + 1;
        self.typing = Some((lane, done));
        self.codes.get(lane).is_none_or(|code| done >= code.len())
    }
}

impl Wall {
    fn lane_width(&self) -> i32 {
        BOARD / i32::try_from(self.lanes.codes.len().max(1)).unwrap_or(1)
    }

    pub(super) fn lane_at(&self, x: i32) -> usize {
        let lane = usize::try_from(x.max(0) / self.lane_width()).unwrap_or(0);
        lane.min(self.lanes.codes.len().saturating_sub(1))
    }

    #[doc = "The place to stand for a landing: as near the middle of its lane as the staff allows, so the lane steers the ball."]
    pub(super) fn stand(&self, landing: i32) -> i32 {
        let lane = i32::try_from(self.lane_at(landing)).unwrap_or(0);
        let middle = lane * self.lane_width() + self.lane_width() / 2;
        let reach = self.half() * 3 / 4;
        middle.clamp(landing - reach, landing + reach).clamp(HALF, BOARD - HALF)
    }
}
