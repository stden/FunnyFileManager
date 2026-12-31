//! Purpose: Typed metadata, effect classifications, and validated filter primitives
//! for the MCP tool catalog.

use std::fmt;

use crate::TOOL_NAMES;

/// Logical tool groups selectable via `--tools` / `FFM_MCP_TOOLS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToolGroup {
    Core,
    Write,
    Search,
    Batch,
    Bookmarks,
    Symlinks,
    Analysis,
    S3,
    Keepass,
    System,
    Session,
}

impl ToolGroup {
    /// Canonical lowercase group name for CLI help and validation errors.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Core => "core",
            Self::Write => "write",
            Self::Search => "search",
            Self::Batch => "batch",
            Self::Bookmarks => "bookmarks",
            Self::Symlinks => "symlinks",
            Self::Analysis => "analysis",
            Self::S3 => "s3",
            Self::Keepass => "keepass",
            Self::System => "system",
            Self::Session => "session",
        }
    }

    /// Parse a single group name, case-insensitively.
    ///
    /// # Errors
    ///
    /// Returns an error string when `raw` does not name a known tool group.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "core" => Ok(Self::Core),
            "write" => Ok(Self::Write),
            "search" => Ok(Self::Search),
            "batch" => Ok(Self::Batch),
            "bookmarks" => Ok(Self::Bookmarks),
            "symlinks" => Ok(Self::Symlinks),
            "analysis" => Ok(Self::Analysis),
            "s3" => Ok(Self::S3),
            "keepass" => Ok(Self::Keepass),
            "system" => Ok(Self::System),
            "session" => Ok(Self::Session),
            _ => Err(format!(
                "unknown tool group `{raw}`; valid groups: core, write, search, batch, bookmarks, symlinks, analysis, s3, keepass, system, session"
            )),
        }
    }
}

/// Whether a mutating tool only creates/appends or overwrites/deletes existing state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MutationImpact {
    Additive,
    Destructive,
}

/// Whether repeating a mutating call with identical arguments has the same result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Idempotency {
    NonIdempotent,
    Idempotent,
}

/// Semantic mutation behavior exposed in MCP tool annotations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolEffect {
    ReadOnly,
    Mutating {
        impact: MutationImpact,
        idempotency: Idempotency,
    },
}

impl ToolEffect {
    #[must_use]
    pub const fn is_read_only(self) -> bool {
        matches!(self, Self::ReadOnly)
    }

    #[must_use]
    pub const fn is_destructive(self) -> bool {
        matches!(
            self,
            Self::Mutating {
                impact: MutationImpact::Destructive,
                ..
            }
        )
    }

    #[must_use]
    pub const fn is_idempotent(self) -> bool {
        match self {
            Self::ReadOnly => true,
            Self::Mutating { idempotency, .. } => matches!(idempotency, Idempotency::Idempotent),
        }
    }
}

/// Whether a tool operates strictly within the configured local root or talks to external services.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolBoundary {
    LocalConfined,
    OpenWorld,
}

impl ToolBoundary {
    #[must_use]
    pub const fn is_open_world(self) -> bool {
        matches!(self, Self::OpenWorld)
    }
}

/// Execution strategy for dispatching an MCP tool handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchKind {
    BlockingSync,
    Async,
}

/// Audit log visibility level for completed tool invocations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditVisibility {
    Standard,
    Sensitive,
}

/// Static dispatch, safety, and audit metadata for a single MCP tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolMeta {
    pub group: ToolGroup,
    pub effect: ToolEffect,
    pub boundary: ToolBoundary,
    pub dispatch: DispatchKind,
    pub audit: AuditVisibility,
}

/// Group allow-list for runtime tool filtering.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum GroupScope {
    #[default]
    All,
    Only(Vec<ToolGroup>),
}

/// Validated canonical MCP tool identifier present in [`TOOL_NAMES`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ToolName(&'static str);

impl ToolName {
    /// Parses a tool name against the compiled [`TOOL_NAMES`] registry.
    ///
    /// # Errors
    ///
    /// Returns an error string when `raw` is not in [`TOOL_NAMES`].
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        TOOL_NAMES
            .iter()
            .copied()
            .find(|&registered| registered == trimmed)
            .map(Self)
            .ok_or_else(|| format!("unknown tool in --disable-tools: `{raw}`"))
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for ToolName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
