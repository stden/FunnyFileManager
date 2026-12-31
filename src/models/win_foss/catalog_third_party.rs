//! Purpose: Common third-party proprietary software to FOSS replacement rules.

use super::catalog::{rule, ReplaceRule, ELEMENT, FIREFOX, LIBREWOLF, NEXTCLOUD, SYNCTHING};
use super::catalog_alts::alt;
use super::catalog_more::{JOPLIN, LOGSEQ, NOTEPAD_PP, RUSTDESK, VLC};
use super::oss_rules::NameMatch;
use super::types::AppCategory;

pub(super) const RULES: &[ReplaceRule] = &[
    rule(
        NameMatch::Contains("google chrome"),
        AppCategory::Browser,
        FIREFOX,
        Some(LIBREWOLF),
    ),
    rule(
        NameMatch::Contains("winrar"),
        AppCategory::Utilities,
        alt("7-Zip", "LGPL-2.1", "7zip.7zip", "Free RAR/ZIP/7z archiver"),
        None,
    ),
    rule(
        NameMatch::Contains("adobe acrobat"),
        AppCategory::Office,
        alt(
            "SumatraPDF",
            "GPL-3.0",
            "SumatraPDF.SumatraPDF",
            "Fast PDF & eBook reader",
        ),
        None,
    ),
    rule(
        NameMatch::Contains("photoshop"),
        AppCategory::MediaAndGraphics,
        alt("GIMP", "GPL-3.0", "GIMP.GIMP", "Open image editor"),
        Some(alt(
            "Krita",
            "GPL-3.0",
            "KDE.Krita",
            "Digital painting and PSD",
        )),
    ),
    rule(
        NameMatch::StartsWith("slack"),
        AppCategory::ChatAndVideo,
        ELEMENT,
        None,
    ),
    rule(
        NameMatch::StartsWith("discord"),
        AppCategory::ChatAndVideo,
        ELEMENT,
        None,
    ),
    rule(
        NameMatch::Contains("teamviewer"),
        AppCategory::SystemAndRemote,
        RUSTDESK,
        None,
    ),
    rule(
        NameMatch::Contains("anydesk"),
        AppCategory::SystemAndRemote,
        RUSTDESK,
        None,
    ),
    rule(
        NameMatch::StartsWith("notion"),
        AppCategory::NotesAndTasks,
        LOGSEQ,
        Some(JOPLIN),
    ),
    rule(
        NameMatch::StartsWith("obsidian"),
        AppCategory::NotesAndTasks,
        LOGSEQ,
        Some(JOPLIN),
    ),
    rule(
        NameMatch::Contains("sublime text"),
        AppCategory::Developer,
        alt("VSCodium", "MIT", "VSCodium.VSCodium", "Open code editor"),
        Some(NOTEPAD_PP),
    ),
    rule(
        NameMatch::Contains("postman"),
        AppCategory::Developer,
        alt(
            "Bruno",
            "MIT",
            "Bruno.Bruno",
            "Git-friendly offline API client",
        ),
        None,
    ),
    rule(
        NameMatch::Contains("docker desktop"),
        AppCategory::Developer,
        alt(
            "Podman Desktop",
            "Apache-2.0",
            "RedHat.Podman-Desktop",
            "Daemonless containers",
        ),
        None,
    ),
    rule(
        NameMatch::Contains("1password"),
        AppCategory::Utilities,
        alt(
            "Bitwarden",
            "GPL-3.0",
            "Bitwarden.Bitwarden",
            "Audited password manager",
        ),
        Some(alt(
            "KeePassXC",
            "GPL-3.0",
            "KeePassXCTeam.KeePassXC",
            "Local `.kdbx` vault",
        )),
    ),
    rule(
        NameMatch::Contains("spotify"),
        AppCategory::MediaAndGraphics,
        VLC,
        None,
    ),
    rule(
        NameMatch::Contains("dropbox"),
        AppCategory::CloudSync,
        NEXTCLOUD,
        Some(SYNCTHING),
    ),
    rule(
        NameMatch::Contains("total commander"),
        AppCategory::Utilities,
        alt(
            "Far Manager",
            "BSD-3-Clause",
            "FarGroup.FarManager",
            "Open dual-panel TUI manager",
        ),
        None,
    ),
];
