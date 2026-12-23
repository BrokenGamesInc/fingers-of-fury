use crate::data::{side_of, text};
use crate::rng::Rng;
use crate::{Cue, Hands, Key, Placing, Round, Score};

const LONGEST_TICK_MS: u32 = 50;

#[doc = "The screen the game is on."]
#[derive(Debug, Clone, Copy)]
pub enum Scene {
    #[doc = "The title screen."]
    Title,
    #[doc = "Placing the hands."]
    Hands(Hands),
    #[doc = "Catching stars."]
    Play(Round),
    #[doc = "How the last stage went."]
    Result(Score),
}

#[doc = "The whole game: the screen it is on and its source of chance."]
#[derive(Debug, Clone, Copy)]
pub struct Game {
    scene: Scene,
    rng: Rng,
}

impl Game {
    #[doc = "A game on its title screen, drawing its stars from a seed."]
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { scene: Scene::Title, rng: Rng::new(seed) }
    }

    #[doc = "The screen the game is on."]
    #[must_use]
    pub const fn scene(&self) -> Scene {
        self.scene
    }

    #[doc = "Takes one key going down. The front end drops key repeats."]
    pub fn press(&mut self, key: Key) -> Option<Cue> {
        match key {
            Key::Escape => self.scene = Scene::Title,
            Key::Space => self.proceed(),
            Key::Letter(letter) => return self.typed(letter),
        }
        None
    }

    #[doc = "Takes one key coming up."]
    pub fn release(&mut self, key: Key) {
        let (Scene::Hands(hands), Key::Letter(letter)) = (&mut self.scene, key) else { return };
        if let Some(side) = side_of(letter) {
            hands.hold(side, false);
        }
    }

    #[doc = "Moves time on by some milliseconds, never by more than one long frame."]
    pub fn tick(&mut self, ms: u32) -> Option<Cue> {
        let Scene::Play(round) = &mut self.scene else { return None };
        let cue = round.tick(ms.min(LONGEST_TICK_MS));
        if !round.cleared() {
            return cue;
        }
        let done = *round;
        self.finish(done);
        Some(Cue::Clear)
    }

    fn typed(&mut self, letter: u8) -> Option<Cue> {
        match &mut self.scene {
            Scene::Hands(hands) => hands.press(side_of(letter)?),
            Scene::Play(round) => round.press(side_of(letter)),
            _ => None,
        }
    }

    fn proceed(&mut self) {
        match self.scene {
            Scene::Title => self.scene = Scene::Hands(Hands::default()),
            Scene::Hands(hands) if hands.placing() == Placing::Ready => self.open(0),
            Scene::Result(score) => self.leave(score),
            _ => {}
        }
    }

    fn leave(&mut self, score: Score) {
        if score.passed() {
            self.scene = Scene::Title;
        } else {
            self.open(last_stage());
        }
    }

    fn open(&mut self, at: usize) {
        self.scene = Round::open(at, self.rng).map_or(Scene::Title, Scene::Play);
    }

    fn finish(&mut self, round: Round) {
        self.rng = round.rng();
        if round.at() < last_stage() {
            self.open(round.at() + 1);
        } else {
            self.scene = Scene::Result(round.score());
        }
    }
}

fn last_stage() -> usize {
    text("stages").split(',').count().saturating_sub(1)
}
