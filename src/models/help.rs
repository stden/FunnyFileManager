//! Help content is shared by its renderer and scroll bounds.

pub const HELP_LINES: &[&str] = &[
    "Far Manager style navigation:",
    "F1: Toggle this help window",
    "Ctrl+Q: Preview the selected file in the other panel",
    "F9 > Commands > File panel filter",
    "F2: User menu | F3: View | F4: Edit (F2 saves, F7 searches)",
    "Alt+F4: Edit with $EDITOR or VS Code",
    "F5: Copy | F6: Move/Rename | F7: New directory | F8: Delete",
    "F9: Menu | F10: Quit | F11: Plugins | F12: Switch screens",
    "Ctrl+W: Task list | Ctrl+O: Toggle console",
    "Tab: Switch panels | PgUp/PgDn: Move one screen",
    ":  - command line (Tab completes verbs, args & cd paths)",
    ":debug - slow actions and errors",
    ":winevents application errors 50 - Windows event log",
    ":torrent add <file.torrent or magnet> | :torrent",
    ":torrent pause <id> | :torrent resume <id>",
    ":llms - models and clients | :chats - local AI sessions",
    ":md / :pdf - preview or export selected Markdown",
    ":seo site.seo - audit pages",
    "F9 > Commands > Cloudflare DNS > g - Google Search Console TXT",
    ":mcp, :winmsg, :winperf, :winbottlenecks - diagnostics",
];
