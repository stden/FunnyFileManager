//! Profile fixtures use an inert runner and a private temporary directory.
use super::*;

#[test]
fn test_clear_gemini_preserves_antigravity_and_unrelated_files() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join(".gemini");
    for folder in ["tmp/chats", "antigravity", "unknown"] {
        fs::create_dir_all(root.join(folder)).unwrap();
        fs::write(root.join(folder).join("data"), "original").unwrap();
    }
    fs::write(root.join("oauth_creds.json"), "{}").unwrap();
    clear_gemini(&root).unwrap();
    clear_gemini(&root).unwrap();
    assert!(!root.join("tmp").exists());
    assert!(!root.join("oauth_creds.json").exists());
    for name in ["antigravity/data", "unknown/data"] {
        assert_eq!(fs::read_to_string(root.join(name)).unwrap(), "original");
    }
}

#[test]
fn test_unavailable_logout_preserves_profiles_and_sibling_settings() {
    let temp = tempfile::tempdir().unwrap();
    let host = Host::default();
    let home = temp.path();
    fs::write(home.join(".claude.json"), "keep").unwrap();
    for client in [AiClient::Claude, AiClient::Codex] {
        let root = home.join(client.folder());
        fs::create_dir(&root).unwrap();
        fs::write(root.join("settings"), "keep").unwrap();
        assert!(logout(&host, home, client).is_err());
        assert!(run(&host, home, client).is_err());
        assert_eq!(fs::read_to_string(root.join("settings")).unwrap(), "keep");
    }
    assert_eq!(
        fs::read_to_string(home.join(".claude.json")).unwrap(),
        "keep"
    );
}

#[test]
fn test_reset_refuses_file_or_repository_in_place_of_profile() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join(".gemini");
    fs::write(&root, "keep").unwrap();
    assert!(directory(&root).is_err());
    assert!(run(&Host::default(), temp.path(), AiClient::Gemini).is_err());
    assert_eq!(fs::read_to_string(&root).unwrap(), "keep");
    fs::remove_file(&root).unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::write(root.join("settings.json"), "keep").unwrap();
    assert!(run(&Host::default(), temp.path(), AiClient::Gemini).is_err());
    assert_eq!(
        fs::read_to_string(root.join("settings.json")).unwrap(),
        "keep"
    );
}
