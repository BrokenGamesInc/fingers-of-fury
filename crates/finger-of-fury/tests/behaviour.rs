#![doc = "Cucumber behaviour tests that drive the shipped game executable."]
#![allow(clippy::needless_pass_by_ref_mut, reason = "cucumber steps take mutable world")]

mod steps;

use cucumber::World;
use steps::Console;

fn main() {
    futures::executor::block_on(Console::cucumber().fail_on_skipped().run_and_exit("features"));
}
