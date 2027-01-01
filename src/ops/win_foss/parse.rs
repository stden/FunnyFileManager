//! Purpose: Registry Uninstall parser and case-insensitive inventory deduplication.

use std::collections::BTreeMap;

use crate::models::win_foss::{classify, AppName, AppSource, InstalledApp};

/// Intermediate discovered application record prior to deduplication and classification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RawApp {
    pub name: AppName,
    pub version: Option<String>,
    pub publisher: Option<String>,
    pub source: AppSource,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum EntryVisibility {
    #[default]
    Visible,
    Excluded,
}

#[derive(Default)]
struct UninstallBlock {
    name: Option<String>,
    version: Option<String>,
    publisher: Option<String>,
    visibility: EntryVisibility,
}

impl UninstallBlock {
    fn feed(&mut self, key: &str, value: &str) {
        match key {
            "DisplayName" => self.name = non_empty(value),
            "DisplayVersion" => self.version = non_empty(value),
            "Publisher" => self.publisher = non_empty(value),
            "SystemComponent" if value == "0x1" || value == "1" => {
                self.visibility = EntryVisibility::Excluded;
            }
            "ParentKeyName" if !value.trim().is_empty() => {
                self.visibility = EntryVisibility::Excluded;
            }
            "ReleaseType" if value.contains("Update") || value.contains("Hotfix") => {
                self.visibility = EntryVisibility::Excluded;
            }
            _ => {}
        }
    }

    fn finish(self) -> Option<RawApp> {
        let EntryVisibility::Visible = self.visibility else {
            return None;
        };
        let name = AppName::new(self.name.as_deref()?)?;
        Some(RawApp {
            name,
            version: self.version,
            publisher: self.publisher,
            source: AppSource::Registry,
        })
    }
}

/// Parses stdout from `reg.exe query <UninstallKey> /s`.
pub(super) fn parse_uninstall_registry(output: &str) -> Vec<RawApp> {
    let mut apps = Vec::new();
    let mut current = UninstallBlock::default();
    for line in output.lines() {
        if line.trim().starts_with("HKEY_") {
            if let Some(app) = std::mem::take(&mut current).finish() {
                apps.push(app);
            }
            continue;
        }
        if let Some((key, value)) = split_reg_value(line) {
            current.feed(key, value);
        }
    }
    if let Some(app) = current.finish() {
        apps.push(app);
    }
    apps
}

/// Deduplicates case-insensitively (preferring `Registry`) and classifies each application.
pub(super) fn build_inventory(raw: Vec<RawApp>) -> Vec<InstalledApp> {
    let mut by_name: BTreeMap<String, RawApp> = BTreeMap::new();
    for item in raw {
        merge_raw_entry(&mut by_name, item);
    }
    by_name
        .into_values()
        .map(|entry| {
            let status = classify(entry.name.as_str());
            InstalledApp {
                name: entry.name,
                version: entry.version,
                publisher: entry.publisher,
                source: entry.source,
                status,
            }
        })
        .collect()
}

fn merge_raw_entry(by_name: &mut BTreeMap<String, RawApp>, item: RawApp) {
    let key = item.name.as_str().to_ascii_lowercase();
    match by_name.get_mut(&key) {
        Some(existing)
            if existing.source == AppSource::StoreApp && item.source == AppSource::Registry =>
        {
            let fallback_ver = existing.version.take();
            let fallback_pub = existing.publisher.take();
            *existing = RawApp {
                name: item.name,
                version: item.version.or(fallback_ver),
                publisher: item.publisher.or(fallback_pub),
                source: AppSource::Registry,
            };
        }
        Some(existing) => {
            if existing.version.is_none() {
                existing.version = item.version;
            }
            if existing.publisher.is_none() {
                existing.publisher = item.publisher;
            }
        }
        None => {
            by_name.insert(key, item);
        }
    }
}

fn non_empty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn split_reg_value(line: &str) -> Option<(&str, &str)> {
    for marker in ["REG_SZ", "REG_EXPAND_SZ", "REG_DWORD"] {
        if let Some((left, right)) = line.split_once(marker) {
            let left_ws = left.chars().last().is_some_and(char::is_whitespace);
            let right_ws = right.is_empty() || right.starts_with(char::is_whitespace);
            if left_ws && right_ws {
                return Some((left.trim(), right.trim()));
            }
        }
    }
    None
}
