use crate::place::path_from;
use crate::{Progress, decode, encode, load, read, write};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn a_progress_survives_a_round_trip_through_a_file() {
    let path =
        std::env::temp_dir().join(format!("finger-save-{}", std::process::id())).join("s.txt");
    let (best, stars, habits) = (vec![10, 200], vec![1, 3], vec![90, 4, 0, 7]);
    let progress = Progress {
        best,
        stars,
        learned: vec![1, 0, 1],
        habits,
        seat: 2,
        warmed: 20_000,
        off: vec![1, 0],
    };
    write(&path, &progress).unwrap();
    assert_eq!(read(&path).unwrap(), progress);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn the_last_level_of_the_last_game_joins_an_older_shorter_save_on_disk() {
    let path = scratch("slots");
    write(&path, &decode("v2 6 90 80")).unwrap();
    let mut progress = read(&path).unwrap();
    progress.record((3 * 32 + 14, 166_000));
    write(&path, &progress).unwrap();
    let kept = read(&path).unwrap();
    assert_eq!([0, 1, 2, 110].map(|slot| kept.best_of(slot)), [90, 80, 0, 166_000]);
    assert_eq!(kept.stars, [1, 1, 1, 1, 1]);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn the_first_version_of_the_save_is_still_read() {
    assert_eq!(decode("1 100").stars, [1]);
    assert_eq!(decode("0 52"), Progress::default());
    assert_eq!(decode(&encode(&Progress::default())), Progress::default());
}

#[test]
fn the_second_version_keeps_its_scores_and_its_beaten_levels() {
    let old = decode("v2 4 30200 0 8025");
    assert_eq!((old.best, old.stars), (vec![30200, 0, 8025], vec![1, 1, 1]));
    assert_eq!(decode("v2 1").stars, Vec::<u32>::new());
    assert_eq!(decode("v2 4000000000").stars.len(), 14);
}

#[test]
fn writing_the_same_habits_again_changes_nothing_and_fewer_never_win() {
    let path = scratch("habits");
    let habits = |held: &[u32]| Progress { habits: held.to_vec(), ..Progress::default() };
    for (written, kept) in
        [([50, 3], [50, 3]), ([50, 3], [50, 3]), ([9, 1], [50, 3]), ([51, 2], [51, 2])]
    {
        write(&path, &habits(&written)).unwrap();
        assert_eq!(read(&path).unwrap().habits, kept);
    }
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn a_save_from_before_the_lessons_counts_its_beaten_levels_as_learned() {
    assert_eq!(decode("v2 4 30200 0 8025").learned, [1, 1, 1]);
    let stars = "0 2".to_owned() + &" 0".repeat(30) + " 3";
    assert_eq!(decode(&format!("v3\nstars {stars}")).learned, [1, 1]);
    assert_eq!(decode(&format!("v3\nstars {stars}\nlearned")).learned, Vec::<u32>::new());
}

#[test]
fn a_best_is_never_lost() {
    let mut progress = Progress::default();
    progress.record((1, 90));
    progress.record((1, 40));
    assert_eq!((progress.best_of(1), progress.best_of(4)), (90, 0));
}

#[test]
fn the_save_of_a_user_is_a_file_of_its_own() {
    assert_eq!(crate::path().file_name().unwrap(), "save.txt");
}

fn placed(named: &[(&str, &Path)]) -> PathBuf {
    let held = |name: &str| named.iter().find(|(key, _)| *key == name);
    path_from(|name| held(name).map(|(_, base)| OsString::from(base)))
}

#[test]
fn an_empty_or_relative_data_folder_is_passed_over_for_the_home() {
    let home = std::env::temp_dir();
    let usual = home.join(".local/share/finger-of-fury/save.txt");
    for skipped in ["", "data"] {
        let named = [("XDG_DATA_HOME", Path::new(skipped)), ("HOME", home.as_path())];
        assert_eq!(placed(&named), usual, "{skipped:?}");
    }
}

#[test]
fn a_named_data_folder_comes_before_the_home() {
    let (home, data) = (std::env::temp_dir(), std::env::temp_dir().join("data"));
    let named = [("HOME", home.as_path()), ("XDG_DATA_HOME", data.as_path())];
    assert_eq!(placed(&named), data.join("finger-of-fury/save.txt"));
    assert_eq!(placed(&[]), Path::new("save.txt"));
}

fn scratch(name: &str) -> PathBuf {
    let folder = format!("finger-save-{name}-{}", std::process::id());
    std::env::temp_dir().join(folder).join("s.txt")
}

#[test]
fn a_save_that_could_not_be_read_at_the_start_is_not_lost_later() {
    let path = scratch("stale");
    let held = |best: &[u32], stars: &[u32]| {
        let (best, stars) = (best.to_vec(), stars.to_vec());
        let learned = vec![1; stars.len()];
        Progress { best, stars, learned, ..Progress::default() }
    };
    write(&path, &held(&[700, 20], &[3, 1])).unwrap();
    write(&path, &held(&[40, 50, 60], &[1, 2, 1])).unwrap();
    assert_eq!(read(&path).unwrap(), held(&[700, 50, 60], &[3, 2, 1]));
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn one_bad_byte_costs_one_score_and_not_the_save() {
    let path = scratch("bad");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"v3\nbest 7\xff0 20\nst\xffrs 1\nseat 2").unwrap();
    let kept = Progress { best: vec![0, 20], seat: 2, ..Progress::default() };
    assert_eq!(read(&path).unwrap(), kept);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn a_save_that_names_its_lesson_counts_the_rows_already_passed() {
    let learned = |text| decode(text).learned;
    assert_eq!(learned("HomeKeys 40"), Vec::<u32>::new());
    assert_eq!(learned("TopRow 500"), [1; 5]);
    assert_eq!(learned("Last 900"), [1; 10]);
}

#[test]
fn an_older_save_is_taken_in_only_while_there_is_no_newer_one() {
    let (new, old) = (scratch("import-new"), scratch("import-old"));
    std::fs::create_dir_all(old.parent().unwrap()).unwrap();
    std::fs::write(&old, "TopRow 500").unwrap();
    assert_eq!(load(&new, &old), (decode("TopRow 500"), false));
    write(&new, &decode("Last 1")).unwrap();
    assert_eq!(load(&new, &old).0.learned, [1; 10]);
    for path in [new, old] {
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}

#[test]
fn a_file_that_is_not_a_save_is_put_aside_and_told() {
    let path = scratch("garbled");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "garbled").unwrap();
    assert_eq!(load(&path, Path::new("")), (Progress::default(), true));
    assert_eq!(std::fs::read_to_string(path.with_file_name("save-old-1.txt")).unwrap(), "garbled");
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn a_save_that_cannot_be_read_is_told() {
    let path = scratch("unread");
    std::fs::create_dir_all(&path).unwrap();
    assert_eq!(load(&path, Path::new("")), (Progress::default(), true));
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn each_running_game_writes_through_its_own_side_file() {
    let side = crate::file::side_of(Path::new("a/save.txt"));
    assert!(side.to_string_lossy().contains(&std::process::id().to_string()), "{side:?}");
}

#[test]
fn a_new_start_does_not_bring_the_older_save_back() {
    let (new, old) = (scratch("fresh-new"), scratch("fresh-old"));
    std::fs::create_dir_all(old.parent().unwrap()).unwrap();
    std::fs::write(&old, "TopRow 500").unwrap();
    write(&new, &decode("Last 1")).unwrap();
    crate::shelve(&new).unwrap();
    assert_eq!(load(&new, &old), (Progress::default(), false));
    for path in [new, old] {
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
