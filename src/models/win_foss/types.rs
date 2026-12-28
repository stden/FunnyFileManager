//! Purpose: Core domain types, enums, and newtypes for installed apps and FOSS matches.

use std::fmt;

/// Validated non-empty display name of an installed application.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AppName(String);

impl AppName {
    /// Trims `raw` and returns `None` if nothing remains.
    #[must_use]
    pub fn new(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        (!trimmed.is_empty()).then(|| Self(trimmed.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AppName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Static exact `winget` package identifier for an open-source replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WingetPackageId(&'static str);

impl WingetPackageId {
    #[must_use]
    pub const fn new(id: &'static str) -> Self {
        Self(id)
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }

    #[must_use]
    pub fn install_command(self) -> String {
        format!("winget install --id {} -e", self.0)
    }
}

impl fmt::Display for WingetPackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// Where an installed Windows application entry was discovered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppSource {
    Registry,
    StoreApp,
}

impl AppSource {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Registry => "Desktop",
            Self::StoreApp => "Store",
        }
    }
}

/// Functional category of a Windows desktop or Store application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppCategory {
    Office,
    Browser,
    CloudSync,
    Email,
    ChatAndVideo,
    Developer,
    AiTools,
    MediaAndGraphics,
    NotesAndTasks,
    SystemAndRemote,
    Utilities,
}

impl AppCategory {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Office => "Office & PDF",
            Self::Browser => "Browser",
            Self::CloudSync => "Cloud & Sync",
            Self::Email => "Email",
            Self::ChatAndVideo => "Chat & Video",
            Self::Developer => "Developer",
            Self::AiTools => "AI Tools",
            Self::MediaAndGraphics => "Media & Graphics",
            Self::NotesAndTasks => "Notes & Tasks",
            Self::SystemAndRemote => "System & Remote",
            Self::Utilities => "Utilities",
        }
    }
}

/// One curated open-source replacement recommendation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FossAlternative {
    pub name: &'static str,
    pub license: &'static str,
    pub winget_id: Option<WingetPackageId>,
    pub note: &'static str,
}

/// Category and primary/secondary open-source replacements for a proprietary app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FossMatch {
    pub category: AppCategory,
    pub primary: FossAlternative,
    pub secondary: Option<FossAlternative>,
}

/// Open-source classification for one discovered application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppStatus {
    Replaceable(FossMatch),
    AlreadyOpenSource {
        category: AppCategory,
        license: &'static str,
    },
    Other,
}

impl AppStatus {
    #[must_use]
    pub const fn rank(self) -> u8 {
        match self {
            Self::Replaceable(_) => 0,
            Self::AlreadyOpenSource { .. } => 1,
            Self::Other => 2,
        }
    }

    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Replaceable(_) => "FOSS?",
            Self::AlreadyOpenSource { .. } => "OSS",
            Self::Other => "Other",
        }
    }

    #[must_use]
    pub const fn category(self) -> Option<AppCategory> {
        match self {
            Self::Replaceable(matched) => Some(matched.category),
            Self::AlreadyOpenSource { category, .. } => Some(category),
            Self::Other => None,
        }
    }
}

/// One installed application record after deduplication and FOSS classification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledApp {
    pub name: AppName,
    pub version: Option<String>,
    pub publisher: Option<String>,
    pub source: AppSource,
    pub status: AppStatus,
}
