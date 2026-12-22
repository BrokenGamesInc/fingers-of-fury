#![doc = include_str!("../docs/targets/bench.md")]

use criterion::{Criterion, criterion_group, criterion_main};
use game_core::LessonId;
use game_save::{Progress, decode, encode};
use std::hint::black_box;

fn round_trip_a_save(c: &mut Criterion) {
    let held = Progress { found: true, lesson: LessonId::TopRow, score: 120 };
    c.bench_function("encode and decode a save", |b| b.iter(|| decode(&encode(black_box(held)))));
}

criterion_group!(benches, round_trip_a_save);
criterion_main!(benches);
