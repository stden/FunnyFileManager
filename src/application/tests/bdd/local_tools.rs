//! Local tool scenarios never use a real CLI home or process runner.
use super::BehaviorWorld;
use crate::models::{AiClient, Confirm, Overlay, QuestionPurpose};
use cucumber::{given, then};
use std::fs;

const CLIENTS: [AiClient; 3] = [AiClient::Codex, AiClient::Gemini, AiClient::Claude];

#[given("isolated local CLI profiles")]
fn profiles(world: &mut BehaviorWorld) {
    let case = world.case();
    let home = case.root.path().join("profiles");
    for client in CLIENTS {
        let dir = home.join(client.folder());
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("settings.json"), "original").unwrap();
    }
    case.app.live.mcp_host.home = Some(home);
}

#[then(expr = "the profile reset asks for {string} with No selected")]
fn confirmation(world: &mut BehaviorWorld, expected: String) {
    let Overlay::Question(question) = &world.case().app.overlay else {
        panic!("no confirmation")
    };
    let QuestionPurpose::ResetClient(client) = question.purpose() else {
        panic!("wrong action")
    };
    assert_eq!(client.name(), expected);
    assert_eq!(question.answer(), Confirm::No);
}

#[then("all isolated profiles are unchanged")]
fn unchanged(world: &mut BehaviorWorld) {
    closed(world);
    for client in CLIENTS {
        let dir = world
            .case()
            .root
            .path()
            .join("profiles")
            .join(client.folder());
        assert_eq!(
            fs::read_to_string(dir.join("settings.json")).unwrap(),
            "original"
        );
    }
}

#[then("the tool dialog is closed")]
fn closed(world: &mut BehaviorWorld) {
    assert!(!world.case().app.overlay.is_active());
}
