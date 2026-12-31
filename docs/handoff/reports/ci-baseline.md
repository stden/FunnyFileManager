<!-- Purpose: Records which CI jobs fail on the unmodified upstream commit. -->

# CI baseline on unmodified `main` (commit `06daa1c`)

Run 51761992709 (`workflow_dispatch`) in the private copy, 2026-12-25. Lint workflow: success.

| Job                                                                                                                        | Result    | Cause                                                                                                                                                           |
| -------------------------------------------------------------------------------------------------------------------------- | --------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Mutation testing (diff), shards 0–3                                                                                        | failure   | Step "Diff to mutate" exits with 128: a manual run has no base ref, so no diff file is produced                                                                 |
| Colorer feature (FFI + real schemes)                                                                                       | failure   | Line coverage 99.99 %: `src/application/system_temp_cleanup_jobs.rs` line 38 is not executed                                                                    |
| Windows (100% Rust coverage, TUI BDD)                                                                                      | failure   | `conpty_session_test::conpty_live_session_runs_program_pause_video_mode_typeahead_and_clean_exit` panics at `tests\integration_suite\conpty_session_test.rs:42` |
| BDD (s3 feature, windows-2025)                                                                                             | cancelled | Step "S3 unit tests (feature-gated)" stopped at the 30-minute limit                                                                                             |
| MCP application sessions (windows-2025)                                                                                    | cancelled | Stopped at the time limit                                                                                                                                       |
| All other jobs (macOS, Tests & Coverage on Linux, MCP Server, Lint, cargo-deny, BDD on Linux, size budget, Windows Clippy) | success   |                                                                                                                                                                 |

These failures are present before any change of this work and are not caused by it.
