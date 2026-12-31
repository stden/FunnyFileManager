<!-- Purpose: Contract for FFM's headless --automation protocol and the ffm-mcp session tools. -->

# 🤖 Remote Control & Headless Automation

FunnyFileManager (FFM) exposes a headless stdio automation session protocol (`--automation`) and 9 stateful session tools inside `ffm-mcp` (out of 63 total MCP tools). Both require explicit opt-in. See also [FFM application sessions over MCP](tutorials/mcp-application.md).

## 🔒 Security Model & Authority Limits

- Controlling FFM interactively grants full user-level UI authority (panels, editor, dialogs, F8 delete, shell commands).
- `ffm-mcp` disables session tools by default (`FfmServer.application_allowed == false`): callers must set `FFM_MCP_ALLOW_APPLICATION=1` and must not run with `FFM_MCP_READONLY=1`.
- Starting a session validates `--root` under `FFM_MCP_ROOT`. Use `--isolated` to isolate configuration/history state for headless runs.
- `SessionManager` (`mcp/src/automation/registry.rs`) caps concurrency at **4** simultaneous sessions (`Semaphore::new(4)`), enforces a **5-second** startup handshake timeout, and applies a **15-second** response timeout (`RESPONSE_TIMEOUT`).
- `FFM_MCP_FFM_BINARY` overrides the `ffm` executable path spawned by `ffm-mcp` (defaults to `ffm` on `PATH`).

## 🔌 Headless `--automation` Protocol (`src/automation/`)

Start FFM headlessly over stdin/stdout pipes:

```sh
ffm --automation --root <dir> [--width <20..400>] [--height <8..200>] [--isolated]
```

- Default viewport size is `120×40` (`src/automation/options.rs`).
- Transport is newline-delimited UTF-8 JSON frames (`VERSION = 1`).
- Frame bounds: `ffm` caps incoming request frames at `MAX_FRAME = 4 MiB` (`src/automation/protocol.rs`); `ffm-mcp` caps requests at `MAX_REQUEST_BYTES = 4 MiB` and responses at `MAX_FRAME_BYTES = 8 MiB` (`mcp/src/automation/protocol.rs`).
- Startup emits a handshake greeting containing `protocol_version: 1` and initial `state`.

### Operations (`Request` in `src/automation/protocol.rs`)

| Operation | Fields                        | Purpose                                                             |
| --------- | ----------------------------- | ------------------------------------------------------------------- |
| `catalog` | `{}`                          | Return supported UI/panel contexts and action catalog               |
| `state`   | `{}`                          | Snapshot panels, selection, active overlay, status, and screen text |
| `action`  | `context`, `action`           | Dispatch a named typed action in its context                        |
| `input`   | `keys`, `text`, `mouse`       | Inject key chords, pasted text, and mouse events                    |
| `wait`    | `timeout_ms` (default `1000`) | Wait until background work or UI settles up to the deadline         |
| `resize`  | `width`, `height`             | Resize the headless virtual terminal                                |
| `cancel`  | `{}`                          | Request cancellation of in-flight work                              |
| `close`   | `{}`                          | Cleanly shut down the headless session                              |

## 🧰 MCP Session Tools (`mcp/src/tools/application/`)

When `FFM_MCP_ALLOW_APPLICATION=1` (and not `FFM_MCP_READONLY=1`), `ffm-mcp` authorizes these 9 tools (`mcp/src/tool_names.rs`), each wrapping the `--automation` channel:

| MCP Tool              | Underlying Behavior                                                  |
| --------------------- | -------------------------------------------------------------------- |
| `ffm_session_start`   | Spawn `ffm --automation --root ...` and complete version handshake   |
| `ffm_session_catalog` | Query available action contexts and action names                     |
| `ffm_session_state`   | Read current panels, overlay, status bar, and rendered screen buffer |
| `ffm_session_action`  | Trigger an explicit action by `context` and `action` name            |
| `ffm_session_input`   | Send `keys`, `text`, or `mouse` input events                         |
| `ffm_session_wait`    | Wait for UI/worker state changes up to `timeout_ms`                  |
| `ffm_session_resize`  | Resize the virtual terminal dimensions                               |
| `ffm_session_cancel`  | Cancel active background work inside the session                     |
| `ffm_session_close`   | Terminate and remove the session, releasing its semaphore permit     |

## 🧪 Verification

- Unit & protocol tests: `cargo test --lib automation` and `cargo test --manifest-path mcp/Cargo.toml`
- End-to-end process-boundary tests (`mcp/tests/application_sessions.rs`):

```sh
cargo build --locked --bin ffm
cargo build --locked --manifest-path mcp/Cargo.toml --bin ffm-mcp
FFM_APPLICATION_TEST_BINARY="$PWD/target/debug/ffm" \
  cargo test --locked --manifest-path mcp/Cargo.toml --test application_sessions -- --ignored
```
