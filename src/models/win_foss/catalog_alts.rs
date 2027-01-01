//! Purpose: Shared curated open-source alternative definitions referenced across rule tables.

use super::types::{FossAlternative, WingetPackageId};

pub(super) const fn alt(
    name: &'static str,
    license: &'static str,
    winget: &'static str,
    note: &'static str,
) -> FossAlternative {
    FossAlternative {
        name,
        license,
        winget_id: if winget.is_empty() {
            None
        } else {
            Some(WingetPackageId::new(winget))
        },
        note,
    }
}

pub(super) const VIDEO_EDITOR_TWO: FossAlternative = alt(
    "Shotcut", // spellchecker:disable-line
    "GPL-3.0",
    "Meltytech.Shotcut", // spellchecker:disable-line
    "FFmpeg video editor",
);

pub(super) const EXCALIDRAW: FossAlternative = alt(
    "Excalidraw (Web)",
    "MIT",
    "",
    "Hand-drawn collaborative whiteboard",
);

pub(super) const SUPER_PROD: FossAlternative = alt(
    "Super Productivity",
    "MIT",
    "JohannesMill.SuperProductivity",
    "Local tasks & timeboxing",
);

pub(super) const LIBRE_HWM: FossAlternative = alt(
    "LibreHardwareMonitor",
    "MPL-2.0",
    "LibreHardwareMonitor.LibreHardwareMonitor",
    "Open hardware sensors",
);
