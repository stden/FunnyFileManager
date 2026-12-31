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
