use crate::{Progress, decode, encode, read, write};

#[test]
fn a_progress_survives_a_round_trip_through_a_file() {
    let path =
        std::env::temp_dir().join(format!("finger-save-{}", std::process::id())).join("s.txt");
    let progress = Progress { passed: true, best: 91 };
    write(&path, progress).unwrap();
    assert_eq!(read(&path).unwrap(), progress);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn text_that_is_no_save_is_a_fresh_progress() {
    assert_eq!(decode("HomeKeys 120"), Progress::default());
    assert_eq!(decode(&encode(Progress::default())), Progress::default());
}

#[test]
fn a_pass_and_a_best_are_never_lost() {
    let best = Progress::default().with(true, 90).with(false, 40);
    assert_eq!(best, Progress { passed: true, best: 90 });
}

#[test]
fn the_save_of_a_user_is_a_file_of_its_own() {
    assert_eq!(crate::path().file_name().unwrap(), "save.txt");
}
