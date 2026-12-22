#![doc = "The scored run the property and behaviour tests build."]

use game_core::Run;

#[doc = "A run of `correct` hits and `missed` misses."]
pub(crate) const fn run_of(correct: u32, missed: u32) -> Run {
    let mut run = Run::new();
    let mut index = 0;
    while index < correct {
        run = run.hit();
        index += 1;
    }
    index = 0;
    while index < missed {
        run = run.miss();
        index += 1;
    }
    run
}
