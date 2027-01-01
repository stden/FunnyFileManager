//! Gherkin acceptance tests against production dispatch, workers and rendering.

#![expect(
    clippy::future_not_send,
    reason = "Cucumber's generated constructor awaits a world owning a single-threaded test backend and clipboard"
)]

use cucumber::{writer::Stats as _, World as _};

mod ai_assistant;
mod automation_commands;
mod case;
mod cloudflare_dns;
mod command_line;
mod common;
mod database_explorer;
mod delete_progress;
mod directory_reading;
mod disk_cleanup;
mod documents;
mod editor;
mod editor_search;
mod find_file;
mod holiday;
mod image;
mod image_fixtures;
mod jira_issues;
mod local_tools;
mod lsp;
mod lsp_fixture;
mod mcp_remote;
mod menu_settings;
mod network;
mod network_drives;
mod network_worker;
mod panel_badges;
mod panels;
mod queue;
mod quick_search;
mod quick_view;
mod remote_panels;
mod samples;
mod selection_marks;
mod server_profiles;
mod space_analysis;
mod spec_dsl;
mod spec_dsl_checks;
mod spec_dsl_ru;
mod statistics;
mod tasks;
mod temp_cleanup;
mod themes;
mod things_catalog;
mod token_usage;
mod tree_panel;
mod viewer;
mod win_bottlenecks;
mod win_foss;
mod win_opt;
mod workflow_developer;
mod workflow_file_ops;
mod workflow_sort;
mod wsl;

use case::Case;

#[derive(cucumber::World, Default)]
struct BehaviorWorld {
    case: Option<Case>,
    ai: Option<ai_assistant::Fixture>,
    cloudflare: Option<cloudflare_dns::Fixture>,
    database: Option<database_explorer::Fixture>,
    jira: Option<jira_issues::Fixture>,
    mcp_remote: Option<mcp_remote::Fixture>,
    mounts: Option<network_drives::Fixture>,
    profiles: Option<server_profiles::Fixture>,
    usage: Option<token_usage::Fixture>,
    temp_cleanup: Option<temp_cleanup::Fixture>,
    things: Option<things_catalog::Fixture>,
    directory_reading: Option<directory_reading::Fixture>,
    delete_progress: Option<delete_progress::Fixture>,
    win_opt: Option<win_opt::Fixture>,
    win_bottlenecks: Option<win_bottlenecks::Fixture>,
    win_foss: Option<win_foss::Fixture>,
    wsl: Option<std::sync::Arc<wsl::FixtureWsl>>,
}

impl std::fmt::Debug for BehaviorWorld {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BehaviorWorld")
            .field("screen", &self.case.as_ref().map(|case| case.screen.text()))
            .finish_non_exhaustive()
    }
}

impl BehaviorWorld {
    fn case(&mut self) -> &mut Case {
        self.case
            .as_mut()
            .expect("the workspace Given step runs first")
    }
}

#[test]
fn recent_features_bdd() {
    std::thread::Builder::new()
        .name("recent-features-bdd".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(run_scenarios)
        .unwrap()
        .join()
        .unwrap();
}

fn run_scenarios() {
    let writer = futures::executor::block_on(
        BehaviorWorld::cucumber()
            .with_cli(cucumber::cli::Opts::<_, _, _, cucumber::cli::Empty>::default())
            .max_concurrent_scenarios(1)
            .fail_on_skipped()
            .run(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/behavior_features"
            )),
    );
    assert!(
        !writer.execution_has_failed(),
        "BDD scenarios must all pass"
    );
    assert_eq!(writer.skipped_steps(), 0, "every step must be implemented");
    assert!(
        writer.passed_steps() > 0,
        "BDD feature files must be discovered"
    );
}
