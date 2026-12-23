#![forbid(unsafe_code)]
#![doc = "Runs the scenarios of the first lesson."]

use cucumber::{World, given, then, when};
use game_core::{Ball, Game, Key, Scene, Side};

#[doc = "The slice of time one frame of a test takes."]
const FRAME_MS: u32 = 20;

#[doc = "More frames than any lesson needs."]
const FRAMES: usize = 200_000;

#[derive(Debug, World)]
#[world(init = Self::fresh)]
struct Player {
    game: Game,
}

impl Player {
    const fn fresh() -> Self {
        Self { game: Game::new(7) }
    }

    fn tap(&mut self, letter: u8) {
        self.game.press(Key::Letter(letter));
        self.game.release(Key::Letter(letter));
    }

    fn place(&mut self) {
        self.game.press(Key::Space);
        self.tap(b'F');
        self.tap(b'J');
        self.game.press(Key::Letter(b'F'));
        self.game.press(Key::Letter(b'J'));
        self.game.press(Key::Space);
    }

    fn play(&mut self, mut choose: impl FnMut(Side) -> u8) {
        for _ in 0..FRAMES {
            let Scene::Play(round) = self.game.scene() else { return };
            if let Ball::Falling { side, .. } = round.ball() {
                let letter = choose(side);
                self.tap(letter);
            }
            self.game.tick(FRAME_MS);
        }
    }

    const fn end(&mut self) -> Scene {
        std::mem::replace(&mut self.game, Game::new(7)).scene()
    }
}

fn passed(scene: Scene) -> bool {
    matches!(scene, Scene::Result(score) if score.passed())
}

const fn letter_of(side: Side) -> u8 {
    match side {
        Side::Left => b'F',
        Side::Right => b'J',
    }
}

#[given("a new game")]
const fn new_game(player: &mut Player) {
    *player = Player::fresh();
}

#[given("a player at the first star")]
fn at_star(player: &mut Player) {
    player.place();
}

#[given("a player at the last round")]
fn at_last_round(player: &mut Player) {
    player.place();
    for _ in 0..FRAMES {
        let Scene::Play(round) = player.game.scene() else { break };
        if round.target() == 20 {
            return;
        }
        if let Ball::Falling { side, .. } = round.ball() {
            player.tap(letter_of(side));
        }
        player.game.tick(FRAME_MS);
    }
}

#[then("the lesson is failed")]
fn is_failed(player: &mut Player) {
    let scene = player.end();
    assert!(matches!(scene, Scene::Result(score) if !score.passed()), "not failed: {scene:?}");
}

#[when("the player presses space")]
fn space(player: &mut Player) {
    player.game.press(Key::Space);
}

#[when("the player taps f")]
fn tap_f(player: &mut Player) {
    player.tap(b'F');
}

#[when("the player taps j")]
fn tap_j(player: &mut Player) {
    player.tap(b'J');
}

#[when("the player holds f and j together")]
fn hold(player: &mut Player) {
    player.game.press(Key::Letter(b'F'));
    player.game.press(Key::Letter(b'J'));
}

#[when("the player always presses the letter of the star")]
fn reads(player: &mut Player) {
    player.play(letter_of);
}

#[when("the player presses only f")]
fn only_f(player: &mut Player) {
    player.play(|_| b'F');
}

#[when("the player alternates f and j")]
fn alternates(player: &mut Player) {
    let mut turn = false;
    player.play(move |_| {
        turn = !turn;
        if turn { b'F' } else { b'J' }
    });
}

#[when("the player slips once and then reads the letters")]
fn slips(player: &mut Player) {
    let mut slipped = false;
    player.play(move |side| {
        let right = letter_of(side);
        if std::mem::replace(&mut slipped, true) { right } else { b'G' }
    });
}

#[when("the player presses escape")]
fn escape(player: &mut Player) {
    player.game.press(Key::Escape);
}

#[then("the title is showing")]
fn titled(player: &mut Player) {
    assert!(matches!(player.end(), Scene::Title), "not on the title");
}

#[then("the last round is running again")]
fn retried(player: &mut Player) {
    assert!(matches!(player.end(), Scene::Play(round) if round.target() == 20), "not retried");
}

#[then("a star round is running")]
fn running(player: &mut Player) {
    assert!(matches!(player.end(), Scene::Play(_)), "no round is running");
}

#[then("the lesson is passed")]
fn is_passed(player: &mut Player) {
    let scene = player.end();
    assert!(passed(scene), "not passed: {scene:?}");
}

#[then("the lesson is not passed")]
fn not_passed(player: &mut Player) {
    assert!(!passed(player.end()), "passed without reading");
}

fn main() {
    futures::executor::block_on(Player::cucumber().fail_on_skipped().run_and_exit("features"));
}
