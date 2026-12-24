use game_core::{Cabinet, Game, Key, Past, Scene, Trouble};

const FRAME_MS: u32 = 20;
const USUAL_MS: u32 = 300;

#[doc = "What a simulated player does badly, and how often: so many presses in ten."]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flaw {
    None,
    Even,
    Patient,
    Swap(u8, u8),
    Miss(u8, [u8; 3]),
    Slow(u8),
    Finger([u8; 3], [u8; 3]),
    Rush,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Pupil {
    pub(crate) flaw: Flaw,
    count: u32,
    waited: u32,
}

impl Pupil {
    pub(crate) const fn new(flaw: Flaw) -> Self {
        Self { flaw, count: 2_463_534_242, waited: 0 }
    }

    fn pause(self, game: &Game, key: u8) -> u32 {
        let slow = matches!(self.flaw, Flaw::Slow(held) if held == key);
        match self.flaw {
            Flaw::Even => 700,
            Flaw::Patient if waits(game) => u32::MAX,
            _ if slow => 700,
            _ => USUAL_MS,
        }
    }

    fn typed(self, key: u8) -> u8 {
        let slips = self.count % 10 < 4;
        match self.flaw {
            Flaw::Swap(one, other) if slips && key == one => other,
            Flaw::Swap(one, other) if slips && key == other => one,
            Flaw::Miss(held, others) if slips && key == held => self.any(others),
            Flaw::Finger(held, others) if slips && held.contains(&key) => self.any(others),
            Flaw::Rush if self.count.is_multiple_of(4) => beside(key),
            _ => key,
        }
    }

    fn any(self, keys: [u8; 3]) -> u8 {
        let at = usize::try_from(self.count / 10 % 3).unwrap_or(0);
        keys.get(at).copied().unwrap_or(b'A')
    }

    pub(crate) fn step(&mut self, game: &mut Game) {
        self.waited += FRAME_MS;
        if let Some(key) = game.wanted().filter(|key| self.waited >= self.pause(game, *key)) {
            self.waited = 0;
            self.count = stirred(self.count);
            let typed = if key == b' ' { Key::Space } else { Key::Letter(self.typed(key)) };
            game.press(typed);
        }
        game.tick(FRAME_MS);
    }
}

const fn stirred(mut held: u32) -> u32 {
    held ^= held << 13;
    held ^= held >> 17;
    held ^ (held << 5)
}

fn beside(key: u8) -> u8 {
    let row = b"QWERTYUIOPQASDFGHJKL;AZXCVBNM,./Z";
    let at = row.iter().position(|held| *held == key).unwrap_or(0);
    row.get(at + 1).copied().unwrap_or(b'A')
}

#[doc = "A player who lets an attacker come to the gold floor, where a hit pays three times."]
fn waits(game: &Game) -> bool {
    let Scene::Fight(fight) = game.scene() else { return false };
    fight.nearest().is_some_and(|foe| foe.closeness() < 780) && fight.foes.len() < 4
}

#[doc = "A game with one line of the main menu opened."]
pub(crate) fn at_line(line: usize, seed: u64, past: Past) -> Game {
    let mut game = Game::returning(seed, past);
    (0..line).for_each(|_| {
        game.press(Key::Move(1));
    });
    game.press(Key::Space);
    game
}

pub(crate) fn sat_down(cabinet: Cabinet, (seed, level): (u64, usize), past: Past) -> Game {
    let mut game = at_line(2, seed, past);
    while game.cabinet() != cabinet {
        game.press(Key::Letter(b'J'));
    }
    game.press(Key::Move(-20));
    game.press(Key::Move(isize::try_from(level - 1).unwrap_or(0)));
    game
}

#[doc = "Plays runs at one level, one after another, until so many keys were judged."]
pub(crate) fn practised(game: &mut Game, pupil: &mut Pupil, presses: u32) {
    let goal = game.past().habits.ever() + presses;
    let lesson = game.lesson();
    while game.past().habits.ever() < goal {
        if !matches!(game.scene(), Scene::Fight(_) | Scene::Arcade(_)) {
            back_to(game, lesson);
        }
        pupil.step(game);
    }
}

fn back_to(game: &mut Game, lesson: usize) {
    if !matches!(game.scene(), Scene::Menu) {
        game.press(Key::Escape);
    }
    let by = isize::try_from(lesson).unwrap_or(0) - isize::try_from(game.lesson()).unwrap_or(0);
    game.press(Key::Move(by));
    game.press(Key::Tab);
}

pub(crate) fn troubles(game: &Game) -> Vec<Trouble> {
    game.past().habits.findings().iter().map(|held| held.trouble).collect()
}
