//! Windows Terminal profiles are tested in a private directory on every host.
use super::*;

fn contents(profile: &Profile) -> Value {
    serde_json::from_slice(&std::fs::read(&profile.path).unwrap()).unwrap()
}

#[test]
fn creates_a_dedicated_profile_and_preserves_its_other_properties() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let executable = dir.path().join("FFM test").join("ffm.exe");
    let profile = Profile::new(dir.path(), &executable)?;
    profile.install(Some(16))?;
    let mut json = contents(&profile);
    let entry = &mut json["profiles"][0];
    assert_eq!(entry["guid"], "{ae00283a-2dbb-5ffe-a759-4deb9a3046e0}");
    assert_eq!(
        entry["commandline"],
        format!("\"{}\"", executable.display())
    );
    assert_eq!(entry["font"]["size"], 16);
    entry["font"]["face"] = "Example".into();
    entry["opacity"] = 90.into();
    std::fs::write(&profile.path, json.to_string())?;
    let another = Profile::new(dir.path(), &dir.path().join("debug.exe"))?;
    another.update(Some(23))?;
    let updated = contents(&profile);
    assert_eq!(updated["profiles"][0]["commandline"], profile.command);
    assert_eq!(updated["profiles"][0]["font"]["size"], 23);
    profile.update(None)?;
    let reset = contents(&profile);
    assert_eq!(reset["profiles"][0]["font"]["face"], "Example");
    assert!(reset["profiles"][0]["font"].get("size").is_none());
    assert_eq!(reset["profiles"][0]["opacity"], 90);
    Ok(())
}

#[test]
fn refuses_a_foreign_or_broken_fragment_without_replacing_it() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let profile = Profile::new(dir.path(), &dir.path().join("ffm.exe"))?;
    profile.install(None)?;
    assert!(contents(&profile)["profiles"][0].get("font").is_none());
    for bytes in ["{", r#"{"profiles":[{"name":"Someone else"}]}"#] {
        std::fs::write(&profile.path, bytes)?;
        assert!(profile.update(Some(16)).is_err());
        assert_eq!(std::fs::read_to_string(&profile.path)?, bytes);
    }
    assert!(Profile::new(Path::new("relative"), &dir.path().join("ffm.exe")).is_err());
    Ok(())
}

#[test]
fn save_setup_updates_only_a_changed_font_after_the_yaml_save_succeeds() -> io::Result<()> {
    use crate::{
        menu::SettingsPage,
        models::{App, Panel},
        ops::menu::settings,
    };
    let temp = tempfile::tempdir()?;
    let panel = Panel::new(temp.path().to_owned())?;
    let mut app = App::with_panels(panel.clone(), panel);
    let profile = Profile::new(temp.path(), &temp.path().join("ffm.exe"))?;
    let path = temp.path().join("settings.yaml");
    settings::load(&mut app, &path)?;
    app.live.font = super::super::Host::WindowsTerminal(profile.clone());
    settings::submit(&mut app, SettingsPage::Editor, "4")?;
    settings::save(&mut app)?;
    assert!(!profile.path.exists());
    settings::submit(&mut app, SettingsPage::FontSize, "19")?;
    assert!(!profile.path.exists());
    let saved = std::fs::read(&path)?;
    std::fs::write(&path, "options: {FontSize: 24}\n")?;
    assert!(settings::save(&mut app).is_err());
    assert!(!profile.path.exists());
    std::fs::write(&path, saved)?;
    settings::save(&mut app)?;
    assert_eq!(contents(&profile)["profiles"][0]["font"]["size"], 19);
    Ok(())
}

#[test]
fn rejects_non_object_font_value_and_unreadable_profile_parent() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let profile = Profile::new(dir.path(), &dir.path().join("ffm.exe"))?;
    profile.install(None)?;
    let bad = format!(r#"{{"profiles":[{{"guid":"{GUID}","font":123}}]}}"#);
    std::fs::write(&profile.path, bad)?;
    assert!(profile.update(Some(16)).is_err());

    let blocker = dir.path().join("not-a-dir");
    std::fs::write(&blocker, "blocker")?;
    let broken = Profile::new(&blocker, &dir.path().join("ffm.exe"))?;
    assert!(broken.update(Some(16)).is_err());
    Ok(())
}

#[test]
fn save_setup_reports_profile_error_after_yaml_save() -> io::Result<()> {
    use crate::{
        menu::SettingsPage,
        models::{App, Panel},
        ops::menu::settings,
    };
    let dir = tempfile::tempdir()?;
    let panel = Panel::new(dir.path().to_owned())?;
    let mut app = App::with_panels(panel.clone(), panel);
    let path = dir.path().join("settings.yaml");
    settings::load(&mut app, &path)?;
    let blocker = dir.path().join("not-a-dir");
    std::fs::write(&blocker, "blocker")?;
    app.live.font =
        super::super::Host::WindowsTerminal(Profile::new(&blocker, &dir.path().join("ffm.exe"))?);
    settings::submit(&mut app, SettingsPage::FontSize, "19")?;
    settings::save(&mut app)?;
    assert!(app.status_text().contains("Font profile failed:"));
    Ok(())
}

#[cfg(unix)]
#[test]
fn rejects_non_utf8_executable_paths() {
    use std::os::unix::ffi::OsStrExt;
    let dir = tempfile::tempdir().unwrap();
    let exe = Path::new(std::ffi::OsStr::from_bytes(b"/\xff/ffm"));
    assert!(Profile::new(dir.path(), exe).is_err());
}

#[cfg(windows)]
#[test]
fn rejects_surrogate_executable_names_and_invalid_profile_paths() {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    let temp = tempfile::tempdir().unwrap();
    let exe = temp.path().join(OsString::from_wide(&[0xD800]));
    assert!(Profile::new(temp.path(), &exe).is_err());
    let mut invalid = Profile::new(temp.path(), &temp.path().join("ffm.exe")).unwrap();
    invalid.path = temp.path().join("invalid\0fragment");
    assert_eq!(
        invalid.read().unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
}
