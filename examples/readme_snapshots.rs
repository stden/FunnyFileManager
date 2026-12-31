//! Export the screens shown in the README, rendered from an invented project.
//! Run: `sh scripts/screenshots.sh`, which fixes the feature set as well.

use std::{
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use funny_file_manager::{
    copy::CopyPrompt,
    menu::{Heading, Menu},
    models::{App, DirEntry, EntryKind, FileName, FileSize, Modified, Overlay, Panel, Viewer},
    ui,
};
use ratatui::{backend::TestBackend, Terminal};

#[path = "support/clock.rs"]
mod clock;
#[path = "support/snapshot.rs"]
mod snapshot;

const ROOT: &str = "/demo/station";
/// 2026-01-15 09:00:00 UTC.
const FIRST_CHANGE: u64 = 1_768_467_600;
const REPORT: &str = include_str!("support/demo_report.rs.txt");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The panels print local dates and the prompt prints the login name.
    std::env::set_var("TZ", "UTC");
    for name in ["USER", "LOGNAME", "USERNAME"] {
        std::env::set_var(name, "");
    }
    let directory = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("docs/screenshots"), PathBuf::from);
    for (file, title, overlay) in screens() {
        let mut app = demo_app();
        app.set_overlay(overlay);
        save(&mut app, title, &directory.join(file))?;
    }
    Ok(())
}

fn screens() -> [(&'static str, &'static str, Overlay); 4] {
    let report = Viewer::file(Path::new(ROOT).join("src/report.rs"), REPORT.as_bytes());
    let copy = CopyPrompt::new("2 files", &Path::new(ROOT).join("src"));
    [
        ("panels.svg", "FFM: two file panels", Overlay::None),
        ("viewer.svg", "FFM: F3 viewer", Overlay::Viewer(report)),
        (
            "menu.svg",
            "FFM: F9 menu, Files",
            Overlay::Menu(Menu::open(Heading::Files)),
        ),
        (
            "copy.svg",
            "FFM: F5 copy dialog",
            Overlay::CopyPrompt(Box::new(copy)),
        ),
    ]
}

fn save(app: &mut App, title: &str, output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut terminal = Terminal::new(TestBackend::new(100, 24))?;
    terminal.draw(|frame| ui::ui(frame, app))?;
    let mut buffer = terminal.backend().buffer().clone();
    clock::pin(&mut buffer);
    snapshot::save(&buffer, title, output)
}

fn demo_app() -> App {
    let root = PathBuf::from(ROOT);
    let mut left = Panel::from_entries(
        root.clone(),
        vec![
            folder("..", 0),
            folder("docs", 1),
            folder("src", 2),
            folder("tests", 3),
            file("Cargo.toml", 412, 4),
            file("CHANGELOG.md", 1894, 5),
            file("README.md", 2310, 6),
            file("station.toml", 268, 7),
            script("run.sh", 96, 8),
        ],
    );
    for name in ["Cargo.toml", "README.md"] {
        left.marked.insert(FileName::from(name));
    }
    left.select_named("README.md");
    let right = Panel::from_entries(
        root.join("src"),
        vec![
            folder("..", 2),
            folder("sensors", 9),
            file("main.rs", 1433, 10),
            file("report.rs", 3920, 11),
            file("storage.rs", 5211, 12),
        ],
    );
    App::with_panels(left, right)
}

fn folder(name: &str, day: u64) -> DirEntry {
    entry(name, EntryKind::Directory, 0, day)
}

fn file(name: &str, size: u64, day: u64) -> DirEntry {
    entry(name, EntryKind::File, size, day)
}

fn script(name: &str, size: u64, day: u64) -> DirEntry {
    DirEntry {
        executable: true,
        ..file(name, size, day)
    }
}

fn entry(name: &str, kind: EntryKind, size: u64, day: u64) -> DirEntry {
    let changed = SystemTime::UNIX_EPOCH + Duration::from_secs(FIRST_CHANGE + day * 87_300);
    DirEntry {
        name: name.to_owned(),
        kind,
        size: FileSize::from_bytes(size),
        modified: Modified::new(changed),
        ..DirEntry::default()
    }
}
