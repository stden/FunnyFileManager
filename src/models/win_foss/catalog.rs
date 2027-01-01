//! Purpose: Proprietary Windows application classifier and core FOSS replacement catalog.

use super::catalog_alts::alt;
use super::catalog_more;
use super::catalog_third_party;
use super::oss_rules::{find_open_source, NameMatch};
use super::types::{AppCategory, AppStatus, FossAlternative, FossMatch};

use AppCategory as C;
use NameMatch as M;

pub(super) struct ReplaceRule {
    pub matcher: NameMatch,
    pub found: FossMatch,
}

pub(super) const fn rule(
    matcher: NameMatch,
    category: AppCategory,
    primary: FossAlternative,
    secondary: Option<FossAlternative>,
) -> ReplaceRule {
    ReplaceRule {
        matcher,
        found: FossMatch {
            category,
            primary,
            secondary,
        },
    }
}

/// Classifies an application name as replaceable proprietary, already OSS, or other.
#[must_use]
pub fn classify(name: &str) -> AppStatus {
    let lower = name.trim().to_ascii_lowercase();
    if let Some(status) = find_open_source(&lower) {
        return status;
    }
    if let Some(matched) = RULES
        .iter()
        .chain(catalog_more::RULES.iter())
        .chain(catalog_third_party::RULES.iter())
        .find(|candidate| candidate.matcher.matches(&lower))
    {
        return AppStatus::Replaceable(matched.found);
    }
    AppStatus::Other
}

const F: FossAlternative = alt(
    "LibreOffice",
    "MPL-2.0",
    "TheDocumentFoundation.LibreOffice",
    "Full offline Writer/Calc/Impress suite",
);
const ONLY: FossAlternative = alt(
    "ONLYOFFICE Desktop Editors",
    "AGPL-3.0",
    "ONLYOFFICE.DesktopEditors",
    "High OOXML DOCX/XLSX compatibility",
);
pub(super) const FIREFOX: FossAlternative = alt(
    "Mozilla Firefox",
    "MPL-2.0",
    "Mozilla.Firefox",
    "Independent Gecko browser",
);
pub(super) const LIBREWOLF: FossAlternative = alt(
    "LibreWolf",
    "MPL-2.0",
    "LibreWolf.LibreWolf",
    "Hardened Firefox without telemetry",
);
const ZEN: FossAlternative = alt(
    "Zen Browser",
    "MPL-2.0",
    "Zen-Team.Zen-Browser",
    "Open Gecko",
);
pub(super) const NEXTCLOUD: FossAlternative = alt(
    "Nextcloud Desktop",
    "GPL-2.0",
    "Nextcloud.NextcloudDesktop",
    "Self-hosted cloud drive",
);
pub(super) const SYNCTHING: FossAlternative =
    alt("Syncthing", "MPL-2.0", "Syncthing.Syncthing", "P2P sync");
const THUNDERBIRD: FossAlternative = alt(
    "Mozilla Thunderbird",
    "MPL-2.0",
    "Mozilla.Thunderbird",
    "Open mail & OpenPGP",
);
pub(super) const ELEMENT: FossAlternative = alt(
    "Element (Matrix)",
    "Apache-2.0",
    "Element.Element",
    "Federated E2EE chat",
);
pub(super) const SIGNAL: FossAlternative = alt(
    "Signal Desktop",
    "AGPL-3.0",
    "OpenWhisperSystems.Signal",
    "Audited E2EE messenger",
);
const JITSI: FossAlternative = alt("Jitsi Meet", "Apache-2.0", "", "Self-hosted video calls");
const VSCODIUM: FossAlternative = alt(
    "VSCodium",
    "MIT",
    "VSCodium.VSCodium",
    "MIT VS Code without telemetry",
);
const ZED: FossAlternative = alt(
    "Zed",
    "GPL-3.0",
    "ZedIndustries.Zed",
    "Fast native Rust editor",
);
const OLLAMA: FossAlternative = alt(
    "Ollama",
    "MIT",
    "Ollama.Ollama",
    "Run open-weight LLMs locally",
);
const AIDER: FossAlternative = alt(
    "Aider / OpenCode",
    "Apache-2.0",
    "",
    "Open terminal AI agents",
);
const LLVM: FossAlternative = alt(
    "LLVM / Clang",
    "Apache-2.0",
    "LLVM.LLVM",
    "Open C/C++ toolchain",
);
const MSYS2: FossAlternative = alt(
    "MSYS2 (MinGW-w64)",
    "BSD",
    "MSYS2.MSYS2",
    "GNU GCC + pacman",
);

pub(super) const RULES: &[ReplaceRule] = &[
    rule(M::Contains("microsoft 365"), C::Office, F, Some(ONLY)),
    rule(M::Contains("microsoft office"), C::Office, F, Some(ONLY)),
    rule(
        M::Contains("microsoft edge"),
        C::Browser,
        FIREFOX,
        Some(LIBREWOLF),
    ),
    rule(M::StartsWith("comet"), C::Browser, LIBREWOLF, Some(ZEN)),
    rule(
        M::Contains("onedrive"),
        C::CloudSync,
        NEXTCLOUD,
        Some(SYNCTHING),
    ),
    rule(M::Contains("outlook"), C::Email, THUNDERBIRD, None),
    rule(M::StartsWith("zoom"), C::ChatAndVideo, JITSI, Some(ELEMENT)),
    rule(
        M::Contains("microsoft teams"),
        C::ChatAndVideo,
        ELEMENT,
        Some(JITSI),
    ),
    rule(
        M::Contains("whatsapp"),
        C::ChatAndVideo,
        SIGNAL,
        Some(ELEMENT),
    ),
    rule(
        M::Contains("gem desktop"),
        C::ChatAndVideo,
        ELEMENT,
        Some(SIGNAL),
    ),
    rule(
        M::Contains("visual studio code"),
        C::Developer,
        VSCODIUM,
        Some(ZED),
    ),
    rule(M::Contains("antigravity"), C::AiTools, OLLAMA, Some(AIDER)),
    rule(M::StartsWith("claude"), C::AiTools, OLLAMA, Some(AIDER)),
    rule(M::Contains("copilot"), C::AiTools, OLLAMA, Some(AIDER)),
    rule(M::Contains("openai codex"), C::AiTools, OLLAMA, Some(AIDER)),
    rule(
        M::ContainsAll("visual studio", "build tools"),
        C::Developer,
        LLVM,
        Some(MSYS2),
    ),
];
