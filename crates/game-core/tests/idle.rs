#![forbid(unsafe_code)]
#![doc = "A player who does nothing is beaten, one life at a time."]

use game_core::{Game, Key, Scene};

#[test]
fn an_idle_player_is_beaten() {
    let mut game = Game::new(3, 1);
    game.press(Key::Space);
    for _ in 0..3000 {
        game.tick(50);
    }
    assert!(matches!(game.scene(), Scene::Report(report) if report.score == 0));
}

fn idle_losses() -> Vec<u32> {
    let mut game = Game::new(3, 1);
    game.press(Key::Space);
    let (mut lost, mut lives) = (Vec::new(), 3);
    for frame in 0..3000 {
        game.tick(50);
        let Scene::Fight(fight) = game.scene() else { break };
        if fight.record.lives < lives {
            lives = fight.record.lives;
            lost.push(frame * 50);
        }
    }
    lost
}

#[test]
fn one_freeze_does_not_cost_two_lives_at_once() {
    let lost = idle_losses();
    assert!(lost.len() == 2 && lost.windows(2).all(|pair| pair[1] - pair[0] >= 1500), "{lost:?}");
}
