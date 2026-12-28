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
