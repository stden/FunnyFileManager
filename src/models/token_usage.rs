//! Purpose: Token usage panel state; value types live in `crate::values::token_usage`.

use super::Viewer;
pub use crate::values::token_usage::{
    Provider, ProviderUsage, UsageAccess, UsageError, UsageState,
};
#[cfg(test)]
pub use crate::values::token_usage::{Tokens, UsageTotals};
use std::sync::Arc;

#[derive(Clone)]
pub struct TokenUsagePanel {
    pub(crate) viewer: Viewer,
    pub(crate) state: UsageState,
    pub(crate) generation: Arc<()>,
}

impl TokenUsagePanel {
    pub(crate) fn new() -> Self {
        Self {
            viewer: Viewer::report(
                "Token usage | F5 refresh | Esc close",
                vec!["Loading provider reports...".to_owned()],
            ),
            state: UsageState::Queued,
            generation: Arc::new(()),
        }
    }
}
