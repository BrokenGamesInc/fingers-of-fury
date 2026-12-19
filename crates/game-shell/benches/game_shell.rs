#![doc = "Benchmarks for game-shell."]
use criterion::{Criterion, criterion_group, criterion_main};
use game_shell::add;
use std::hint::black_box;

fn add_small_counts(c: &mut Criterion) {
    c.bench_function("add small counts", |b| b.iter(|| add(black_box(2), black_box(3))));
}

criterion_group!(benches, add_small_counts);
criterion_main!(benches);
