use super::*;

#[test]
fn case_insensitive_search_handles_empty_patterns_and_unicode() {
    assert!(contains_lowercased("anything", ""));
    assert!(contains_lowercased("service-0007_cfg.toml", "0007_cfg"));
    assert!(contains_lowercased("alpha beta", "a b"));
    assert!(!contains_lowercased("alpha beta gamma", "delta"));
    assert!(!contains_lowercased("short", "longer_needle"));
    assert!(contains_lowercased("Straße ÄPFEL", "äpfel"));
    assert!(!contains_lowercased("Straße ÄPFEL", "birne"));
    assert!(contains_lowercased("Отчёт_README.md", "readme"));
    assert!(!contains_lowercased("Отчёт_данные.md", "readme"));
    assert!(contains_lowercased("İstanbul", "i"));
    assert!(contains_lowercased("\u{212a}elvin", "kelvin"));
}

#[test]
fn inaccessible_or_invalid_text_does_not_turn_into_a_match() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("absent");
    let invalid = root.path().join("invalid.txt");
    fs::write(&invalid, [0xff, 0xfe]).unwrap();
    let empty = PreparedPattern::new("");
    let mut run = GrepRun::new(10);
    grep_file(&missing, &empty, &mut run);
    grep_file(&invalid, &empty, &mut run);
    assert_eq!(run.gaps.skipped, 1, "binary text is not an error");
    grep_recursive(&missing, &empty, None, &mut run);
    assert_eq!(run.results, Vec::<serde_json::Value>::new());
}

#[test]
fn content_walk_stops_before_opening_entries_when_its_budget_or_limit_is_full() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("one.txt"), b"match").unwrap();
    let pat = PreparedPattern::new("match");
    let mut spent = GrepRun::new(10);
    spent.budget = 0;
    grep_recursive(root.path(), &pat, None, &mut spent);
    let mut none = GrepRun::new(0);
    grep_recursive(root.path(), &pat, None, &mut none);
    assert_eq!(spent.results, Vec::<serde_json::Value>::new());
    assert!(spent.gaps.truncated, "the budget cut must be visible");
    assert_eq!(spent.visited, 0);
    assert_eq!(none.results, Vec::<serde_json::Value>::new());
    assert!(none.gaps.truncated);
}

#[test]
fn content_walk_skips_directory_links_across_platforms() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("secret.txt"), b"needle").unwrap();
    crate::tests_tools::make_dir_link_cross(outside.path(), &root.path().join("linked"));

    let pat = PreparedPattern::new("needle");
    let mut run = GrepRun::new(10);
    grep_recursive(root.path(), &pat, None, &mut run);
    assert_eq!(run.results, Vec::<serde_json::Value>::new());
}

#[test]
fn content_walk_stops_once_max_results_marks_run_truncated() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.txt"), b"needle\nneedle\n").unwrap();
    fs::write(root.path().join("b.txt"), b"needle\nneedle\n").unwrap();
    let pat = PreparedPattern::new("needle");
    let mut run = GrepRun::new(1);
    grep_recursive(root.path(), &pat, None, &mut run);
    assert!(run.gaps.truncated);
    assert_eq!(run.results.len(), 1);
}
