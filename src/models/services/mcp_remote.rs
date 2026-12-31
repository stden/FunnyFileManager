//! Purpose: Streamable HTTP MCP services browser and tool invocation modal state.

use std::sync::Arc;

use crate::lineedit::LineEditor;
use crate::models::{RowCursor, RowMotion};
use crate::values::mcp_remote::{
    HttpMcpServer, McpCallOutcome, McpRemoteError, McpReply, McpRequest, McpTool,
};

/// Numbers HTTP MCP requests so stale background replies are ignored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct McpRequestId(u64);

impl McpRequestId {
    fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

/// Active column inside the MCP Services browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpFocus {
    Servers,
    Tools,
}

/// Active sub-view inside the MCP Services dialog.
#[derive(Clone)]
pub enum McpMode {
    Browse,
    CallInput {
        tool: String,
        args: LineEditor,
        notice: String,
    },
    Output {
        title: String,
        lines: Vec<String>,
        scroll: usize,
    },
}

/// Lifecycle of the dialog's single off-UI MCP request.
#[derive(Clone)]
pub enum McpActivity {
    Idle,
    Queued {
        id: McpRequestId,
        request: Box<McpRequest>,
    },
    InFlight,
}

/// Interactive browser for Claude Code / Kiro / `ffm.yml` HTTP MCP services.
#[derive(Clone)]
pub struct McpRemoteDialog {
    pub(crate) generation: Arc<()>,
    pub(crate) latest: McpRequestId,
    pub(crate) servers: Vec<HttpMcpServer>,
    pub(crate) server_cursor: RowCursor,
    pub(crate) tools: Vec<McpTool>,
    pub(crate) tool_cursor: RowCursor,
    pub(crate) focus: McpFocus,
    pub(crate) mode: McpMode,
    pub(crate) activity: McpActivity,
    pub(crate) status: String,
}

impl McpRemoteDialog {
    #[must_use]
    pub(crate) fn new(servers: Vec<HttpMcpServer>) -> Self {
        let status = if servers.is_empty() {
            "No HTTP MCP services found — check ~/.kiro/settings/mcp.json, .mcp.json, or ffm.yml"
                .to_owned()
        } else {
            format!("Loaded {} HTTP MCP service(s)", servers.len())
        };
        Self {
            generation: Arc::new(()),
            latest: McpRequestId::default(),
            servers,
            server_cursor: RowCursor::TOP,
            tools: Vec::new(),
            tool_cursor: RowCursor::TOP,
            focus: McpFocus::Servers,
            mode: McpMode::Browse,
            activity: McpActivity::Idle,
            status,
        }
    }

    #[cfg(test)]
    pub(crate) fn queue_list_tools(&mut self) {
        if let Some(first) = self.selected_server().cloned() {
            self.queue(McpRequest::ListTools(first));
        }
    }

    #[must_use]
    pub(crate) fn selected_server(&self) -> Option<&HttpMcpServer> {
        self.servers.get(self.server_cursor.index())
    }

    #[must_use]
    pub(crate) fn selected_tool(&self) -> Option<&McpTool> {
        self.tools.get(self.tool_cursor.index())
    }

    pub(crate) fn move_cursor(&mut self, motion: RowMotion) {
        if let McpMode::Output { lines, scroll, .. } = &mut self.mode {
            let max_rows = lines.len();
            *scroll = RowCursor::at(*scroll, max_rows)
                .moved(motion, max_rows)
                .index();
            return;
        }
        match self.focus {
            McpFocus::Servers => {
                self.server_cursor = self.server_cursor.moved(motion, self.servers.len());
            }
            McpFocus::Tools => {
                self.tool_cursor = self.tool_cursor.moved(motion, self.tools.len());
            }
        }
    }

    pub(crate) fn queue(&mut self, request: McpRequest) {
        let id = self.latest.next();
        self.latest = id;
        request.busy().label().clone_into(&mut self.status);
        self.activity = McpActivity::Queued {
            id,
            request: Box::new(request),
        };
    }

    pub(crate) fn take_queued(&mut self) -> Option<(McpRequestId, McpRequest)> {
        let (next, taken) = match std::mem::replace(&mut self.activity, McpActivity::Idle) {
            McpActivity::Queued { id, request } => (McpActivity::InFlight, Some((id, *request))),
            other => (other, None),
        };
        self.activity = next;
        taken
    }

    #[must_use]
    pub(crate) const fn awaits(&self, id: McpRequestId) -> bool {
        self.latest.0 == id.0
    }

    #[must_use]
    pub(crate) const fn is_busy(&self) -> bool {
        !matches!(self.activity, McpActivity::Idle)
    }

    pub(crate) fn apply_reply(
        &mut self,
        reply: McpReply,
    ) -> Result<Option<String>, McpRemoteError> {
        self.activity = McpActivity::Idle;
        match reply {
            McpReply::Tools(server_name, result) => {
                let tools = result?;
                let count = tools.len();
                self.tools = tools;
                self.tool_cursor = RowCursor::TOP;
                self.focus = McpFocus::Tools;
                let msg = format!("{server_name}: {count} tool(s)");
                self.status.clone_from(&msg);
                Ok(Some(msg))
            }
            McpReply::Called(result) => {
                let call = result?;
                let prefix = match call.outcome {
                    McpCallOutcome::Ok => "",
                    McpCallOutcome::Error => "ERROR: ",
                };
                let title = format!("{prefix}{}:{}", call.server, call.tool);
                let lines = call.text.lines().map(str::to_owned).collect();
                self.mode = McpMode::Output {
                    title,
                    lines,
                    scroll: 0,
                };
                self.status = format!("{} finished", call.tool);
                Ok(None)
            }
        }
    }
}
