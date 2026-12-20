#![doc = "Benchmarks for game-shell."]
use criterion::{Criterion, criterion_group, criterion_main};
use game_core::Lesson;
use game_shell::{apply, drive};
use std::hint::black_box;

fn apply_one_byte(c: &mut Criterion) {
    c.bench_function("apply one byte", |b| {
        b.iter(|| {
            let mut lesson = Lesson::new();
            apply(&mut lesson, black_box(b'f'));
        });
    });
}

fn drive_four_bytes(c: &mut Criterion) {
    c.bench_function("drive four bytes", |b| {
        b.iter(|| {
            let mut lesson = Lesson::new();
            let mut input = std::io::Cursor::new(b"fjdk");
            drive(&mut lesson, &mut input, |_, _| Ok(())).ok();
        });
    });
}

criterion_group!(benches, apply_one_byte, drive_four_bytes);
criterion_main!(benches);
