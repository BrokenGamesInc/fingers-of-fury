#![doc = "Benchmarks for game-core."]
use criterion::{Criterion, criterion_group, criterion_main};
use game_core::Player;

fn create_player(c: &mut Criterion) {
    c.bench_function("create player", |b| b.iter(Player::new));
}

criterion_group!(benches, create_player);
criterion_main!(benches);
