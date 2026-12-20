#![doc = "Benchmarks for game-core."]
use criterion::{Criterion, criterion_group, criterion_main};
use game_core::{Key, Lesson, bot_play};

fn fresh_lesson(c: &mut Criterion) {
    c.bench_function("fresh lesson", |b| b.iter(Lesson::new));
}

fn one_tap(c: &mut Criterion) {
    c.bench_function("one tap", |b| {
        b.iter(|| {
            let mut lesson = Lesson::new();
            lesson.tap(Key::F);
        });
    });
}

fn whole_lesson(c: &mut Criterion) {
    c.bench_function("whole lesson", |b| b.iter(|| bot_play(Lesson::new())));
}

criterion_group!(benches, fresh_lesson, one_tap, whole_lesson);
criterion_main!(benches);
