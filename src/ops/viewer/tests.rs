//! Unit tests for [`super`], moved out of the module so their
//! assertion-failure arms are not measured as unreached production lines.

use super::*;
use std::fs;
use tempfile::TempDir;

mod dir_size;
mod large_file;
mod mcp_status;
mod tests_image;
mod viewing;
