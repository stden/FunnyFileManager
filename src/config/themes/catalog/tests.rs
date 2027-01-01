//! The `themes` folder: which files become themes and what is reported.

use super::*;

fn folder(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in files {
        fs::write(dir.path().join(name), text).unwrap();
    }
    dir
}

#[test]
fn yaml_files_become_themes_in_file_order() {
    let dir = folder(&[
        ("b.yml", "name: second\n"),
        ("a.yaml", "name: first\n"),
        ("notes.txt", "not a theme"),
    ]);
    let (catalog, problems) = Catalog::load(dir.path());
    assert_eq!(catalog.names().collect::<Vec<_>>(), ["first", "second"]);
    assert_eq!(problems, Vec::<String>::new());
    assert!(catalog.find("first").is_some());
    assert!(
        catalog.find("light").is_some(),
        "built-in themes are found too"
    );
    assert!(catalog.find("third").is_none());
}

#[test]
fn a_missing_folder_is_no_themes_and_no_problem() {
    let dir = tempfile::tempdir().unwrap();
    let (catalog, problems) = Catalog::load(&dir.path().join("themes"));
    assert_eq!(catalog.names().count(), 0);
    assert_eq!(problems, Vec::<String>::new());
}

#[test]
fn a_folder_that_cannot_be_listed_is_reported() {
    let dir = folder(&[("themes", "")]);
    let (_, problems) = Catalog::load(&dir.path().join("themes"));
    assert_eq!(problems.len(), 1);
    assert!(problems[0].starts_with("themes: "), "{problems:?}");
}

#[test]
fn a_bad_file_is_reported_and_the_others_load() {
    let large = format!("name: large\n#{}\n", "x".repeat(16 * 1024));
    let dir = folder(&[
        ("a.yaml", "name: [\n"),
        ("b.yaml", "name: good\n"),
        ("c.yaml", "name: good\n"),
        ("d.yaml", &large),
    ]);
    fs::create_dir(dir.path().join("e.yaml")).unwrap();
    fs::write(dir.path().join("f.yaml"), [0xff_u8]).unwrap();
    let (catalog, problems) = Catalog::load(dir.path());
    assert_eq!(catalog.names().collect::<Vec<_>>(), ["good"]);
    let expected = [
        "a.yaml: ",
        "c.yaml: name: \"good\" is already taken",
        "d.yaml: larger than 16 KiB",
        "e.yaml: not a regular file",
        "f.yaml: not UTF-8",
    ];
    assert_eq!(problems.len(), expected.len(), "{problems:?}");
    for (problem, start) in problems.iter().zip(expected) {
        assert!(problem.starts_with(start), "{problem}");
    }
}

#[test]
fn files_past_the_limit_are_left_out() {
    let dir = tempfile::tempdir().unwrap();
    for index in 0..=MAX_THEMES {
        let text = format!("name: t{index:02}\n");
        fs::write(dir.path().join(format!("{index:02}.yaml")), text).unwrap();
    }
    let (catalog, problems) = Catalog::load(dir.path());
    assert_eq!(catalog.names().count(), MAX_THEMES);
    assert_eq!(problems, ["only the first 64 theme files are read"]);
}

#[cfg(unix)]
#[test]
fn an_unreadable_file_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(dir.path().join("gone"), dir.path().join("a.yaml")).unwrap();
    let (_, problems) = Catalog::load(dir.path());
    assert!(problems[0].starts_with("a.yaml: "), "{problems:?}");
}
