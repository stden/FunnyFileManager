//! Purpose: whether the dialog serves F5 Copy or F6 Rename/Move, and which controls each allows.

use super::CopyField;
pub use crate::values::purpose::Purpose;

impl Purpose {
    /// Whether a control applies to this transfer.
    ///
    /// A move has one destination and no filter — Far draws both greyed rather
    /// than hiding them, so the dialog keeps its shape between the two keys.
    #[must_use]
    pub const fn allows(self, field: CopyField) -> bool {
        match field {
            // Following a link on a move would delete what the user had and
            // leave a copy of somewhere else in its place. It is a copying
            // choice, so a move greys it out like the other two.
            CopyField::MultipleDestinations | CopyField::Filter | CopyField::SymlinkContents => {
                matches!(self, Self::Copy)
            }
            _ => true,
        }
    }
}
