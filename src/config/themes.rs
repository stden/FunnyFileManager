//! Purpose: Colour themes: the slots a theme fills, the built-in schemes and
//! the user's theme files.

mod builtin;
mod catalog;
mod color;
mod file;
mod slot;

pub use builtin::{find as builtin, names as builtin_names, BASE};
pub use catalog::{Catalog, MAX_THEMES};
pub use color::{parse, to_256, Display};
pub use slot::{Palette, Slot};
