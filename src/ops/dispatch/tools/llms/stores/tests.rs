//! Tests for stores.

use super::*;

#[test]
fn test_inventory_groups_hugging_face_refs_and_deduplicates_repeated_scans() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for repo in ["models--org--demo", "datasets--org--other"] {
        let refs = root.join(repo).join("refs");
        std::fs::create_dir_all(&refs).unwrap();
        std::fs::write(refs.join("main"), "revision").unwrap();
    }
    std::fs::write(root.join("example.GGUF"), "dummy").unwrap();
    let mut inventory = Inventory::default();
    inventory.scan("Hugging Face", root);
    inventory.scan("Hugging Face", root);
    let names = inventory.entries.into_iter().collect::<Vec<_>>();
    assert_eq!(names.len(), 2);
    assert!(names.iter().any(|name| name.ends_with("models--org--demo")));
    assert!(names.iter().any(|name| name.ends_with("example.GGUF")));
}

#[test]
fn test_inventory_stops_at_the_global_visit_budget() {
    let temp = tempfile::tempdir().unwrap();
    for name in ["one.onnx", "two.gguf"] {
        std::fs::write(temp.path().join(name), "").unwrap();
    }
    let mut found = Inventory {
        visited: 9999,
        ..Inventory::default()
    };
    found.scan("Custom", temp.path());
    assert_eq!(found.visited, 10000);
    assert_eq!(found.entries.len(), 1);
}
#[test]
fn distinguishes_manifests_from_weights_and_ignores_metadata() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("model.gguf"), b"").unwrap();
    std::fs::write(root.join("config.json"), b"{}").unwrap();
    let mut found = Inventory::default();
    found.scan("Custom", root);
    assert_eq!(found.entries.len(), 1);
    found.record("Ollama", root, &root.join("library/demo/latest"));
    assert_eq!(found.entries.len(), 2);
}

#[test]
fn inventory_reads_home_and_env_dirs_and_reports_skipped_entries() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path();
    std::fs::create_dir_all(home.join(".ollama/models/manifests/demo")).unwrap();
    std::fs::write(home.join(".ollama/models/manifests/demo/latest"), "{}").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(
        home.join("missing"),
        home.join(".ollama/models/manifests/dangling"),
    )
    .unwrap();
    let custom_dir = home.join("custom");
    // A ninth nested folder exceeds the scan depth on every platform.
    std::fs::create_dir_all(custom_dir.join("1/2/3/4/5/6/7/8/9")).unwrap();
    std::fs::write(custom_dir.join("weights.onnx"), b"").unwrap();
    let host = Host {
        home: Some(home.to_owned()),
        ..Host::default()
    };
    let joined = std::env::join_paths([Path::new("relative-dir"), &custom_dir]).unwrap();
    let dirs_env = crate::test_support::EnvVarGuard::set("FFM_LLM_DIRS", Path::new(&joined));
    let lines = inventory(&host);
    drop(dirs_env);
    let ollama_env =
        crate::test_support::EnvVarGuard::set("OLLAMA_MODELS", &home.join(".ollama/models"));
    drop(inventory(&host));
    drop(ollama_env);
    assert!(lines.iter().any(|l| l.contains("weights.onnx")));
    assert!(lines.iter().any(|l| l.contains("Partial inventory:")));
}

#[test]
fn scan_with_accounts_for_read_and_entry_errors() {
    let temp = tempfile::tempdir().unwrap();
    let mut inv = Inventory::default();
    inv.scan_with("Custom", temp.path(), |_| {
        Err(io::ErrorKind::PermissionDenied.into())
    });
    inv.scan_with("Custom", temp.path(), |dir| {
        Ok(vec![
            Err(io::ErrorKind::Other.into()),
            Ok(dir.join("vanished.gguf")),
        ])
    });
    assert_eq!(inv.skipped, 3);
}
