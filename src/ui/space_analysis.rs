//! Purpose: Draws the Space analysis dialog (Commands): the folder and its total,
//! what can be reclaimed safely, then one line per entry — size, share, name and
//! the verdict with its reason — the cursor's row marked, and the note on limits.

use ratatui::Frame;

use super::dialog::{self, Ground, Row};
use crate::models::space_analysis::{SpaceAnalysisDialog, SpaceRow};
use crate::models::FileSize;
use crate::status::PathMessage;

const TITLE: &str = "Space analysis";
#[cfg(not(unix))]
const KEYS: &str = "Enter: select in the panel    Esc: close";
#[cfg(unix)]
const KEYS: &str = "F5: full disk usage    Enter: select in the panel    Esc: close";

fn summary(dialog: &SpaceAnalysisDialog) -> String {
    #[cfg(unix)]
    {
        use crate::models::space_analysis::Scan;
        match &dialog.scan {
            Scan::Allocated => {
                return format!(
                    "Allocated {}    One filesystem, hard links counted once",
                    dialog.total
                )
            }
            Scan::Queued | Scan::Running => {
                return "Scanning disk usage… Showing previous results. Esc: cancel".to_owned()
            }
            Scan::Failed(error) => {
                return format!("Full scan failed ({error}). Showing previous results.")
            }
            Scan::Quick => {}
        }
    }
    format!(
        "Total {}    Reclaimable safely {}",
        dialog.total, dialog.reclaimable
    )
}

pub(super) fn render(
    f: &mut Frame<'_>,
    tracker: &mut crate::mouse::DialogMouse,
    dialog: &SpaceAnalysisDialog,
) {
    let folder = PathMessage::quoting("Folder: ", crate::path_display::label(&dialog.folder), "");
    let totals = summary(dialog);
    // Reserve the dialog frame and footer, even on an 80x24 terminal.
    let overhead = 11 + usize::from(!dialog.note.is_empty());
    let visible = usize::from(f.area().height).saturating_sub(overhead);
    let first = (dialog.cursor + 1).saturating_sub(visible);
    let width = match f.area().width {
        100.. => 12,
        80.. => 8,
        60.. => 4,
        _ => 0,
    };
    let lines: Vec<String> = dialog
        .rows
        .iter()
        .enumerate()
        .skip(first)
        .take(visible)
        .map(|(index, row)| line(index == dialog.cursor, row, dialog.total.bytes(), width))
        .collect();
    let mut rows = vec![Row::Path(&folder), Row::Plain(&totals), Row::Divider];
    rows.extend(lines.iter().map(|line| Row::Plain(line.as_str())));
    rows.push(Row::Divider);
    rows.extend((!dialog.note.is_empty()).then_some(Row::Plain(&dialog.note)));
    rows.push(Row::Plain(KEYS));
    let close = [dialog::Button::new("&Close").default_button().focused(true)];
    dialog::render_tracked(f, tracker, TITLE, Ground::Prompt, &rows, &close);
}

/// One entry: the cursor's mark, size, share, name, then the verdict and why.
fn line(selected: bool, row: &SpaceRow, total: u64, width: u8) -> String {
    let mark = if selected { '>' } else { ' ' };
    let size = FileSize::from_bytes(row.bytes).to_string();
    let name = crate::ui::printable_name(&row.name);
    let verdict = format!("{} {}", row.verdict.label(), row.verdict.reason());
    let bar = usage_bar(row.bytes, total, width);
    format!(
        "{mark} {size:>10}  {:>3}%  {bar}{name}  {verdict}",
        row.share
    )
}

/// Scale by measured bytes so even a nonempty entry rounded to 0% has a mark.
fn usage_bar(bytes: u64, total: u64, width: u8) -> String {
    if width == 0 {
        return String::new();
    }
    let units = (u128::from(bytes) * u128::from(width) * 8).div_ceil(u128::from(total.max(1)));
    let mut bar = String::new();
    for column in 0..width {
        bar.push(match units.saturating_sub(u128::from(column) * 8) {
            0 => '░',
            1 => '▏',
            2 => '▎',
            3 => '▍',
            4 => '▌',
            5 => '▋',
            6 => '▊',
            7 => '▉',
            _ => '█',
        });
    }
    bar.push_str("  ");
    bar
}

#[cfg(test)]
mod tests;
