//! Purpose: Central catalog of MCP tool groups, behavior annotations, and
//! runtime tool-surface filters.

use crate::TOOL_NAMES;
use rmcp::{handler::server::router::tool::ToolRouter, model::ToolAnnotations};

mod table;
mod types;

#[cfg(test)]
mod tests;

pub use types::{
    AuditVisibility, DispatchKind, GroupScope, Idempotency, MutationImpact, ToolBoundary,
    ToolEffect, ToolGroup, ToolMeta, ToolName,
};

/// Look up static metadata for a registered tool by name.
#[must_use]
pub fn metadata(name: &str) -> Option<ToolMeta> {
    table::TABLE
        .iter()
        .find_map(|&(entry, meta)| (entry == name).then_some(meta))
}

/// Dispatch strategy for `name`, defaulting to asynchronous if unregistered.
#[must_use]
pub fn dispatch_kind(name: &str) -> DispatchKind {
    metadata(name).map_or(DispatchKind::Async, |meta| meta.dispatch)
}

/// Audit log visibility for `name`, defaulting to standard if unregistered.
#[must_use]
pub fn audit_visibility(name: &str) -> AuditVisibility {
    metadata(name).map_or(AuditVisibility::Standard, |meta| meta.audit)
}

/// Subset filter applied to `FfmServer`'s router at construction time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolFilter {
    pub groups: GroupScope,
    pub disabled: Vec<ToolName>,
}

impl ToolFilter {
    /// Build a validated filter from raw `--tools` and `--disable-tools` names.
    ///
    /// # Errors
    ///
    /// Returns an error string when any group or tool name is unrecognized.
    pub fn from_names(groups: &[String], disabled: &[String]) -> Result<Self, String> {
        Ok(Self {
            groups: parse_groups(groups)?,
            disabled: parse_disabled(disabled)?,
        })
    }

    /// Whether a tool with `name` remains active under this filter.
    #[must_use]
    pub fn allows(&self, name: &str) -> bool {
        if self.disabled.iter().any(|blocked| blocked.as_str() == name) {
            return false;
        }
        match &self.groups {
            GroupScope::All => true,
            GroupScope::Only(allowed_groups) => {
                metadata(name).is_some_and(|meta| allowed_groups.contains(&meta.group))
            }
        }
    }

    /// Remove disabled or excluded routes from `router`.
    pub fn apply<S: Send + Sync + 'static>(&self, router: &mut ToolRouter<S>) {
        if matches!(self.groups, GroupScope::All) && self.disabled.is_empty() {
            return;
        }
        for &name in TOOL_NAMES {
            if !self.allows(name) {
                router.remove_route(name);
            }
        }
    }
}

fn parse_groups(groups: &[String]) -> Result<GroupScope, String> {
    if groups.is_empty() {
        return Ok(GroupScope::All);
    }
    let mut list = Vec::with_capacity(groups.len());
    for raw in groups {
        let group = ToolGroup::parse(raw)?;
        if !list.contains(&group) {
            list.push(group);
        }
    }
    Ok(GroupScope::Only(list))
}

fn parse_disabled(disabled: &[String]) -> Result<Vec<ToolName>, String> {
    let mut list = Vec::with_capacity(disabled.len());
    for raw in disabled {
        let name = ToolName::parse(raw)?;
        if !list.contains(&name) {
            list.push(name);
        }
    }
    Ok(list)
}

/// Populate MCP annotations from the catalog where a route did not declare explicit ones.
pub fn apply_annotations<S>(router: &mut ToolRouter<S>) {
    for &(name, meta) in table::TABLE {
        let Some(route) = router.map.get_mut(name) else {
            continue;
        };
        if route.attr.annotations.is_none() {
            route.attr.annotations = Some(
                ToolAnnotations::new()
                    .read_only(meta.effect.is_read_only())
                    .destructive(meta.effect.is_destructive())
                    .idempotent(meta.effect.is_idempotent())
                    .open_world(meta.boundary.is_open_world()),
            );
        }
    }
}
