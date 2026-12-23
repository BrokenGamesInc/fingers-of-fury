use crate::{Progress, decode, encode, read, write};

#[test]
fn a_progress_survives_a_round_trip_through_a_file() {
    let path =
        std::env::temp_dir().join(format!("finger-save-{}", std::process::id())).join("s.txt");
    let progress = Progress { unlocked: 3, best: vec![10, 200] };
    write(&path, &progress).unwrap();
    assert_eq!(read(&path).unwrap(), progress);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn the_first_version_of_the_save_is_still_read() {
    assert_eq!(decode("1 100").unlocked, 2);
    assert_eq!(decode("0 52"), Progress::default());
    assert_eq!(decode(&encode(&Progress::default())), Progress::default());
}

#[test]
fn an_open_lesson_and_a_best_are_never_lost() {
    let mut progress = Progress::default();
    progress.record(3, (1, 90));
    progress.record(2, (1, 40));
    assert_eq!((progress.unlocked, progress.best_of(1), progress.best_of(4)), (3, 90, 0));
}

#[test]
fn the_save_of_a_user_is_a_file_of_its_own() {
    assert_eq!(crate::path().file_name().unwrap(), "save.txt");
}
