//! Purpose: Store (`AppModel\Repository\Packages`) parser, noise filter, and friendly names.

use crate::models::win_foss::{AppName, AppSource};

use super::parse::RawApp;

const NOISE_PREFIXES: &[&str] = &[
    "Microsoft.NET.",
    "Microsoft.VCLibs",
    "Microsoft.UI.",
    "Microsoft.WindowsAppRuntime",
    "Microsoft.Services.",
    "Microsoft.StorePurchaseApp",
    "Microsoft.DesktopAppInstaller",
    "Microsoft.WindowsStore",
    "Microsoft.SecHealthUI",
    "Microsoft.HEIF",
    "Microsoft.HEVC",
    "Microsoft.VP9",
    "Microsoft.WebMedia",
    "Microsoft.Webp",
    "Microsoft.RawImage",
    "Microsoft.AV1",
    "Microsoft.MPEG2",
    "Microsoft.LanguageExperiencePack",
    "Microsoft.549981C3F5F10",
    "Microsoft.GetHelp",
    "Microsoft.Getstarted",
    "Microsoft.WindowsFeedbackHub",
    "MicrosoftWindows.",
    "Windows.",
];

const KNOWN_APPX: &[(&str, &str)] = &[
    ("Microsoft.OutlookForWindows", "Microsoft Outlook"),
    ("MSTeams", "Microsoft Teams"),
    ("5319275A.WhatsAppDesktop", "WhatsApp"),
    ("Clipchamp.Clipchamp", "Microsoft Clipchamp"),
    ("Microsoft.Paint", "Microsoft Paint"),
    ("Microsoft.ScreenSketch", "Snipping Tool"),
    ("Microsoft.WindowsNotepad", "Windows Notepad"),
    ("Microsoft.Windows.Photos", "Microsoft Photos"),
    ("Microsoft.ZuneMusic", "Windows Media Player"),
    ("Microsoft.YourPhone", "Microsoft Phone Link"),
    (
        "MicrosoftCorporationII.QuickAssist",
        "Microsoft Quick Assist",
    ),
    ("Microsoft.MicrosoftStickyNotes", "Microsoft Sticky Notes"),
    ("Microsoft.Todos", "Microsoft To Do"),
    ("Microsoft.Whiteboard", "Microsoft Whiteboard"),
    ("Microsoft.PowerAutomateDesktop", "Microsoft Power Automate"),
    ("Microsoft.WindowsTerminal", "Windows Terminal"),
    ("Microsoft.WindowsCalculator", "Windows Calculator"),
    ("Microsoft.Copilot", "Microsoft Copilot"),
    ("OpenAI.Codex", "OpenAI Codex Desktop"),
    ("Microsoft.MicrosoftJournal", "Microsoft Journal"),
    ("AnthropicPBC.Claude", "Claude"),
];

/// Parses stdout from `reg.exe query <AppModel\\Repository\\Packages>`.
pub(super) fn parse_appx_packages(output: &str) -> Vec<RawApp> {
    output.lines().filter_map(parse_appx_line).collect()
}

fn parse_appx_line(line: &str) -> Option<RawApp> {
    let trimmed = line.trim();
    if !trimmed.starts_with("HKEY_") {
        return None;
    }
    let leaf = trimmed.rsplit('\\').next()?;
    let (pkg_name, rest) = leaf.split_once('_')?;
    if is_system_noise(pkg_name) {
        return None;
    }
    let version = rest
        .split('_')
        .next()
        .filter(|part| part.chars().next().is_some_and(|ch| ch.is_ascii_digit()))
        .map(str::to_owned);
    let name = AppName::new(&friendly_appx_name(pkg_name))?;
    Some(RawApp {
        name,
        version,
        publisher: None,
        source: AppSource::StoreApp,
    })
}

fn is_system_noise(pkg: &str) -> bool {
    NOISE_PREFIXES.iter().any(|prefix| pkg.starts_with(prefix))
}

fn friendly_appx_name(pkg: &str) -> String {
    if let Some((_, friendly)) = KNOWN_APPX
        .iter()
        .find(|&&(id, _)| pkg.eq_ignore_ascii_case(id))
    {
        return (*friendly).to_owned();
    }
    if let Some((_, tail)) = pkg.split_once('.') {
        return tail.to_owned();
    }
    pkg.to_owned()
}
