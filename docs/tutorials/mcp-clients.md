<!-- Purpose: Connecting ChatGPT, Claude, Grok, Codex, Junie, and Kiro to FunnyFileManager via MCP. -->

# Connecting AI Clients to FunnyFileManager (`ffm-mcp`)

FunnyFileManager ships two complementary integration modes for AI assistants:

1. **One-click local installer (`F9 → Commands → Install MCP server`)** — registers `ffm-mcp` over **stdio** for local desktop/CLI clients (`Claude Code`, `Claude Desktop`, `Codex`, `Grok`, `Junie`, `Kiro`).
2. **Built-in Streamable HTTP transport (`ffm-mcp --http`)** — exposes the same 63 root-confined tools over HTTP/SSE + Bearer authentication for cloud/web clients (**ChatGPT**, **Claude.ai**, **xAI Grok**).

Inspect current status, paths, and endpoints anytime in FFM via **F11 → MCP server status** or `:mcp`.

---

## 1. Streamable HTTP Setup (`ChatGPT`, `Claude.ai`, `Grok` Cloud)

Start `ffm-mcp` on loopback with a strong Bearer token and `--stateless` JSON responses (recommended for cloud connectors):

```bash
FFM_MCP_ROOT=/path/to/workspace \
FFM_MCP_AUTH_TOKEN="$(openssl rand -hex 24)" \
  ffm-mcp --http 127.0.0.1:8765 --stateless \
  --allow-origin https://chatgpt.com \
  --allow-origin https://claude.ai \
  --allow-origin https://grok.com
```

Verify locally:

```bash
curl -s http://127.0.0.1:8765/health
# {"status":"ok","server":"ffm-mcp","tools":63}
```

Expose the local listener over HTTPS with a tunnel or reverse proxy and pass the public host via `--allow-host`:

```bash
ffm-mcp --http 127.0.0.1:8765 --token "$FFM_MCP_AUTH_TOKEN" --stateless \
  --allow-host mcp.example.com
```

### ChatGPT (Apps / Connectors Developer Mode & Responses API)

- **ChatGPT Web / Desktop Connectors**:
  1. Enable **Settings → Connectors → Developer mode**.
  2. Click **Create**, choose **MCP Server**, set the URL to `https://mcp.example.com/mcp`, and configure Authentication → **Bearer token** (`$FFM_MCP_AUTH_TOKEN`).
- **OpenAI Responses API**:
  ```json
  {
    "type": "mcp",
    "server_label": "ffm-mcp",
    "server_url": "https://mcp.example.com/mcp",
    "headers": {
      "Authorization": "Bearer <TOKEN>"
    }
  }
  ```
- **OpenAI Codex CLI (local)**: use **F9 → Commands → Install MCP server → Codex** (`~/.codex/config.toml` or `.codex/config.toml`).

### Claude (`Claude Code`, `Claude Desktop`, `Claude.ai`)

- **Claude Code (local CLI)**: register from **F9 → Commands → Install MCP server** (uses `claude mcp add --scope user` or writes `.mcp.json` for `Current folder`).
- **Claude Desktop (local app)**: select **All projects** in **F9 → Commands → Install MCP server** to update `claude_desktop_config.json` (macOS: `~/Library/Application Support/Claude/claude_desktop_config.json`, Linux: `~/.config/Claude/claude_desktop_config.json`, Windows: `%APPDATA%\Claude\claude_desktop_config.json`, override via `CLAUDE_DESKTOP_CONFIG_DIR`).
- **Claude.ai (Web / Custom Connectors)**: add `https://mcp.example.com/mcp` under **Settings → Connectors → Add custom connector** with Bearer auth.

### Grok (`xAI Remote MCP Tools` & `Grok CLI`)

- **xAI API / Grok Remote MCP**: point xAI's remote `mcp` tool to `https://mcp.example.com/mcp` with header `Authorization: Bearer <TOKEN>` (enable `--stateless` for serverless JSON replies).
- **Grok CLI (local)**: select **Grok** in **F9 → Commands → Install MCP server** to write `~/.grok/settings.json` (`$GROK_HOME/settings.json`) or `.grok/settings.json` (`Current folder`).

---

## 2. Security Checklist

- **Loopback by default**: `--http` defaults to `127.0.0.1:8765`. Non-loopback binds (`0.0.0.0`, LAN, etc.) fail to start unless `--token` or `FFM_MCP_AUTH_TOKEN` is non-empty.
- **DNS rebinding & CORS**: only `localhost`, `127.0.0.1`, `::1`, the bound IP/port, and explicit `--allow-host` entries are accepted. Pass `--allow-origin` only for trusted web origins.
- **Root confinement**: always scope exposed workspaces with `FFM_MCP_ROOT=/path/to/workspace`.
- **Read-only mode**: set `FFM_MCP_READONLY=1` when connecting experimental agents to disable all mutating tools.
- **Sensitive features stay off by default**: `FFM_MCP_ALLOW_KDBX=1` and `FFM_MCP_ALLOW_APPLICATION=1` are opt-in and never enabled over HTTP unless explicitly set.
