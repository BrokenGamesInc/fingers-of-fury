#![doc = "The game executable: a terminal front end over the lesson logic in game-core."]
#![forbid(unsafe_code)]

mod game;
mod run;
mod save;

use run::Player;

#[doc = "Starts the game on the console."]
fn main() -> std::io::Result<()> {
    let out = std::io::stdout();
    let mut input = std::io::stdin();
    let mut locked = out.lock();
    run::run(Player::from_args(), &mut input, &mut locked).map(|_| ())
}

#[cfg(test)]
mod frame_tests;
#[cfg(test)]
mod greet_tests;
#[cfg(test)]
mod save_tests;
#[cfg(test)]
mod tests;
