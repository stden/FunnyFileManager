//! Purpose: Windows media, notes, capture, and vendor utility FOSS replacement rules.

use super::catalog::{rule, ReplaceRule};
use super::catalog_alts::{alt, EXCALIDRAW, LIBRE_HWM, SUPER_PROD, VIDEO_EDITOR_TWO};
use super::oss_rules::NameMatch;
use super::types::{AppCategory, FossAlternative};

use AppCategory as C;
use NameMatch as M;

pub(super) const JOPLIN: FossAlternative = alt(
    "Joplin",
    "AGPL-3.0",
    "Joplin.Joplin",
    "Markdown notes with E2EE",
);
pub(super) const LOGSEQ: FossAlternative = alt(
    "Logseq",
    "AGPL-3.0",
    "Logseq.Logseq",
    "Local-first knowledge graph",
);
const XOURNAL: FossAlternative = alt(
    "Xournal++",
    "GPL-2.0",
    "Xournal++.Xournal++",
    "Stylus ink & PDF notes",
);
pub(super) const RUSTDESK: FossAlternative = alt(
    "RustDesk",
    "AGPL-3.0",
    "RustDesk.RustDesk",
    "Self-hostable remote desktop",
);
pub(super) const VLC: FossAlternative = alt(
    "VLC",
    "GPL-2.0",
    "VideoLAN.VLC",
    "Universal open media player",
);
const MPV: FossAlternative = alt("mpv", "GPL-2.0", "shinchiro.mpv", "Minimalist player");
const OBS: FossAlternative = alt(
    "OBS Studio",
    "GPL-2.0",
    "OBSProject.OBSStudio",
    "Open recording & stream studio",
);
const OPENRGB: FossAlternative = alt(
    "OpenRGB",
    "GPL-2.0",
    "CalcProgrammer1.OpenRGB",
    "Vendor-free RGB control",
);
pub(super) const NOTEPAD_PP: FossAlternative = alt(
    "Notepad++",
    "GPL-3.0",
    "Notepad++.Notepad++",
    "Fast native Win32 editor",
);
const NOTEPAD_NEXT: FossAlternative = alt(
    "NotepadNext",
    "GPL-3.0",
    "dail8859.NotepadNext",
    "Cross-platform editor",
);
const KDENLIVE: FossAlternative = alt(
    "Kdenlive",
    "GPL-3.0",
    "KDE.Kdenlive",
    "Non-linear video editor",
);
const IMAGEGLASS: FossAlternative = alt(
    "ImageGlass",
    "GPL-3.0",
    "DuongDieuPhap.ImageGlass",
    "Fast RAW/HEIC viewer",
);
const NOMACS: FossAlternative = alt("nomacs", "GPL-3.0", "nomacs.nomacs", "Qt image viewer");
const PINTA: FossAlternative = alt("Pinta", "MIT", "Pinta.Pinta", "Layer-based image editor");
const KRITA: FossAlternative = alt("Krita", "GPL-3.0", "KDE.Krita", "Digital painting studio");
const SHAREX: FossAlternative = alt(
    "ShareX",
    "GPL-3.0",
    "ShareX.ShareX",
    "Capture, OCR & workflows",
);
const FLAMESHOT: FossAlternative = alt(
    "Flameshot",
    "GPL-3.0",
    "Flameshot.Flameshot",
    "Instant screenshot annotator",
);
const KDE_CONNECT: FossAlternative = alt(
    "KDE Connect",
    "GPL-2.0",
    "KDE.KDEConnect",
    "LAN phone clipboard & files",
);
const AUTOHOTKEY: FossAlternative = alt(
    "AutoHotkey",
    "GPL-2.0",
    "AutoHotkey.AutoHotkey",
    "Scriptable desktop automation",
);

pub(super) const RULES: &[ReplaceRule] = &[
    rule(
        M::Contains("clipchamp"),
        C::MediaAndGraphics,
        KDENLIVE,
        Some(VIDEO_EDITOR_TWO),
    ),
    rule(
        M::Contains("microsoft photos"),
        C::MediaAndGraphics,
        IMAGEGLASS,
        Some(NOMACS),
    ),
    rule(
        M::Contains("microsoft paint"),
        C::MediaAndGraphics,
        PINTA,
        Some(KRITA),
    ),
    rule(
        M::Contains("snipping tool"),
        C::Utilities,
        SHAREX,
        Some(FLAMESHOT),
    ),
    rule(
        M::Contains("notepad"),
        C::Utilities,
        NOTEPAD_PP,
        Some(NOTEPAD_NEXT),
    ),
    rule(
        M::Contains("sticky notes"),
        C::NotesAndTasks,
        JOPLIN,
        Some(LOGSEQ),
    ),
    rule(
        M::Contains("microsoft journal"),
        C::NotesAndTasks,
        XOURNAL,
        Some(JOPLIN),
    ),
    rule(
        M::Contains("whiteboard"),
        C::NotesAndTasks,
        EXCALIDRAW,
        Some(XOURNAL),
    ),
    rule(
        M::Contains("microsoft to do"),
        C::NotesAndTasks,
        SUPER_PROD,
        Some(JOPLIN),
    ),
    rule(
        M::Contains("windows media player"),
        C::MediaAndGraphics,
        VLC,
        Some(MPV),
    ),
    rule(
        M::Contains("quick assist"),
        C::SystemAndRemote,
        RUSTDESK,
        None,
    ),
    rule(
        M::Contains("phone link"),
        C::SystemAndRemote,
        KDE_CONNECT,
        None,
    ),
    rule(
        M::Contains("nvidia broadcast"),
        C::MediaAndGraphics,
        OBS,
        None,
    ),
    rule(M::Contains("nvidia app"), C::MediaAndGraphics, OBS, None),
    rule(
        M::Contains("gimate"),
        C::SystemAndRemote,
        LIBRE_HWM,
        Some(OPENRGB),
    ),
    rule(M::Contains("gbt_rgb"), C::SystemAndRemote, OPENRGB, None),
    rule(
        M::Contains("power automate"),
        C::Utilities,
        AUTOHOTKEY,
        None,
    ),
];
