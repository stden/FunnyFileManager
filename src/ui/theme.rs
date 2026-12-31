//! Purpose: The Colors and Highlighting settings applied over a drawn frame:
//! Far's blue ground swapped for black or grey, the entry colours flattened
//! when highlighting is off, and a theme or `NO_COLOR` applied to the whole
//! screen.

use crate::command::language::SettingsPage;
use ratatui::Frame;

use super::{palette, FAR_BLUE};
use crate::models::App;

mod recolor;
pub(super) use recolor::{monochrome, recolor};

pub(super) fn apply_theme(f: &mut Frame<'_>, app: &App) {
    // A theme and `NO_COLOR` both read the interface's own grounds later.
    let themed = app.settings.palette().is_some() || app.settings.display.no_color;
    let background = match app.settings.get(SettingsPage::Colors) {
        "black" if !themed => palette::BLACK_BACKGROUND,
        "gray" if !themed => palette::GRAY_BACKGROUND,
        _ => FAR_BLUE,
    };
    let highlighting = app.settings.enabled(SettingsPage::Highlighting);
    if background != FAR_BLUE || !highlighting {
        for cell in &mut f.buffer_mut().content {
            let panel_ground = cell.bg == FAR_BLUE;
            if panel_ground {
                cell.set_bg(background);
            }
            if !highlighting
                && panel_ground
                && matches!(
                    cell.fg,
                    palette::EXECUTABLE
                        | palette::HIDDEN
                        | palette::DIRECTORY
                        | palette::DIRTY_REPO
                        | palette::DATA
                )
            {
                cell.set_fg(palette::FILE);
            }
        }
    }
}

/// The last pass over a frame, overlays included.
pub(super) fn apply_display(f: &mut Frame<'_>, app: &App) {
    if app.settings.display.no_color {
        monochrome(f.buffer_mut());
    } else if let Some(theme) = app.settings.palette() {
        recolor(f.buffer_mut(), &theme);
    }
}
