//! Purpose: Matching rules recognizing installed applications that are already open-source.

use super::types::{AppCategory, AppStatus};

use AppCategory as C;
use NameMatch as M;

/// Case-insensitive name matching strategy for installed software rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NameMatch {
    Exact(&'static str),
    StartsWith(&'static str),
    Contains(&'static str),
    ContainsAll(&'static str, &'static str),
}

impl NameMatch {
    pub(super) fn matches(self, lower: &str) -> bool {
        match self {
            Self::Exact(needle) => lower == needle,
            Self::StartsWith(prefix) => lower.starts_with(prefix),
            Self::Contains(needle) => lower.contains(needle),
            Self::ContainsAll(first, second) => lower.contains(first) && lower.contains(second),
        }
    }
}

pub(super) fn find_open_source(lower: &str) -> Option<AppStatus> {
    OSS_RULES
        .iter()
        .find(|(matcher, _, _)| matcher.matches(lower))
        .map(|(_, category, license)| AppStatus::AlreadyOpenSource {
            category: *category,
            license,
        })
}

const OSS_RULES: &[(NameMatch, AppCategory, &str)] = &[
    // Developer / desktop tools commonly installed on Windows (including this host)
    (M::Contains("far manager"), C::Utilities, "BSD-3-Clause"),
    (M::Exact("git"), C::Developer, "GPL-2.0"),
    (M::StartsWith("git "), C::Developer, "GPL-2.0"),
    (M::StartsWith("git-"), C::Developer, "GPL-2.0"),
    (M::Contains("github cli"), C::Developer, "MIT"),
    (M::StartsWith("llvm"), C::Developer, "Apache-2.0"),
    (M::StartsWith("python "), C::Developer, "PSF"),
    (M::Contains("python 3."), C::Developer, "PSF"),
    (M::Contains("android studio"), C::Developer, "Apache-2.0"),
    (M::StartsWith("powershell 7"), C::Developer, "MIT"),
    (M::StartsWith("powershell-7"), C::Developer, "MIT"),
    (M::Contains("windows terminal"), C::Developer, "MIT"),
    (M::Contains("windows calculator"), C::Utilities, "MIT"),
    (M::Contains("sumatrapdf"), C::Office, "GPL-3.0"),
    (M::Contains("windirstat"), C::Utilities, "GPL-2.0"),
    (M::Contains("ripgrep"), C::Developer, "MIT"),
    (M::Exact("fd"), C::Developer, "MIT / Apache-2.0"),
    (M::Contains("hyperfine"), C::Developer, "MIT / Apache-2.0"),
    (M::Exact("sd"), C::Developer, "MIT"),
    (M::Contains("tokei"), C::Developer, "MIT / Apache-2.0"),
    (M::Contains("ast-grep"), C::Developer, "MIT"),
    (M::StartsWith("mise"), C::Developer, "MIT"),
    (M::Contains("telegram"), C::ChatAndVideo, "GPL-3.0 client"),
    (M::Contains("codex cli"), C::AiTools, "Apache-2.0 CLI"),
    // Popular OpenSource applications
    (M::Contains("firefox"), C::Browser, "MPL-2.0"),
    (M::Contains("librewolf"), C::Browser, "MPL-2.0"),
    (M::Contains("zen browser"), C::Browser, "MPL-2.0"),
    (M::Contains("thunderbird"), C::Email, "MPL-2.0"),
    (M::Contains("libreoffice"), C::Office, "MPL-2.0"),
    (M::Contains("onlyoffice"), C::Office, "AGPL-3.0"),
    (M::Contains("vscodium"), C::Developer, "MIT"),
    (M::Contains("neovim"), C::Developer, "Apache-2.0"),
    (M::Exact("helix"), C::Developer, "MPL-2.0"),
    (M::Contains("notepad++"), C::Utilities, "GPL-3.0"),
    (M::Contains("notepadnext"), C::Utilities, "GPL-3.0"),
    (M::Contains("7-zip"), C::Utilities, "LGPL-2.1"),
    (M::Contains("vlc"), C::MediaAndGraphics, "GPL-2.0"),
    (M::Exact("mpv"), C::MediaAndGraphics, "GPL-2.0"),
    (M::Contains("gimp"), C::MediaAndGraphics, "GPL-3.0"),
    (M::Contains("krita"), C::MediaAndGraphics, "GPL-3.0"),
    (M::Contains("inkscape"), C::MediaAndGraphics, "GPL-3.0"),
    (M::Contains("blender"), C::MediaAndGraphics, "GPL-3.0"),
    (M::Contains("kdenlive"), C::MediaAndGraphics, "GPL-3.0"),
    (M::Contains("shotcut"), C::MediaAndGraphics, "GPL-3.0"), // spellchecker:disable-line
    (M::Contains("obs studio"), C::MediaAndGraphics, "GPL-2.0"),
    (M::Contains("imageglass"), C::MediaAndGraphics, "GPL-3.0"),
    (M::Contains("nomacs"), C::MediaAndGraphics, "GPL-3.0"),
    (M::Exact("pinta"), C::MediaAndGraphics, "MIT"),
    (M::Contains("syncthing"), C::CloudSync, "MPL-2.0"),
    (M::Contains("nextcloud"), C::CloudSync, "GPL-2.0"),
    (M::Exact("rclone"), C::CloudSync, "MIT"),
    (M::Contains("keepass"), C::Utilities, "GPL-2.0 / GPL-3.0"),
    (M::Contains("bitwarden"), C::Utilities, "GPL-3.0"),
    (M::Contains("sharex"), C::Utilities, "GPL-3.0"),
    (M::Contains("flameshot"), C::Utilities, "GPL-3.0"),
    (M::Contains("rustdesk"), C::SystemAndRemote, "AGPL-3.0"),
    (M::Contains("kde connect"), C::SystemAndRemote, "GPL-2.0"),
    (M::Exact("signal"), C::ChatAndVideo, "AGPL-3.0"),
    (M::StartsWith("signal "), C::ChatAndVideo, "AGPL-3.0"),
    (M::StartsWith("element"), C::ChatAndVideo, "Apache-2.0"),
    (M::Contains("jitsi"), C::ChatAndVideo, "Apache-2.0"),
    (M::Contains("openrgb"), C::SystemAndRemote, "GPL-2.0"),
    (
        M::Contains("librehardwaremonitor"),
        C::SystemAndRemote,
        "MPL-2.0",
    ),
    (M::Contains("autohotkey"), C::Utilities, "GPL-2.0"),
    (M::Contains("joplin"), C::NotesAndTasks, "AGPL-3.0"),
    (M::Contains("logseq"), C::NotesAndTasks, "AGPL-3.0"),
    (M::Contains("xournal++"), C::NotesAndTasks, "GPL-2.0"),
    (M::Contains("super productivity"), C::NotesAndTasks, "MIT"),
    (M::Contains("msys2"), C::Developer, "BSD"),
    (M::StartsWith("ollama"), C::AiTools, "MIT"),
    (M::Contains("audacity"), C::MediaAndGraphics, "GPL-3.0"),
    (M::Contains("handbrake"), C::MediaAndGraphics, "GPL-2.0"),
    (M::Contains("calibre"), C::Office, "GPL-3.0"),
    (M::Contains("dbeaver"), C::Developer, "Apache-2.0"),
    (M::Contains("wireshark"), C::Developer, "GPL-2.0"),
    (M::Contains("putty"), C::SystemAndRemote, "MIT"),
    (M::Contains("winscp"), C::SystemAndRemote, "GPL-3.0"),
    (M::Contains("filezilla"), C::SystemAndRemote, "GPL-2.0"),
    (M::Contains("bruno"), C::Developer, "MIT"),
    (M::Contains("podman desktop"), C::Developer, "Apache-2.0"),
];
