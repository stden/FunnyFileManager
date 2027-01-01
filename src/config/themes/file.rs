//! Purpose: One theme file: YAML naming a base theme and the slots it changes.

use ratatui::style::Color;
use serde::Deserialize;
use serde_norway::{Mapping, Value};

use super::{builtin, color, Palette, Slot, BASE};

const MAX_NAME: usize = 40;

/// The values of the Colors setting, which a theme name must not shadow.
const SETTING_VALUES: [&str; 4] = ["blue", "black", "gray", "classic"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ThemeFile {
    name: String,
    base: Option<String>,
    #[serde(default)]
    colors: Mapping,
}

/// The name and colours `text` describes; the error names the field.
pub(super) fn parse_theme(text: &str) -> Result<(String, Palette), String> {
    let file: ThemeFile = serde_norway::from_str(text).map_err(|error| error.to_string())?;
    check_name(&file.name)?;
    let base = file.base.as_deref().unwrap_or(BASE);
    let mut palette =
        builtin(base).ok_or_else(|| format!("base: unknown built-in theme {base:?}"))?;
    for (key, value) in &file.colors {
        let key = key.as_str().unwrap_or("(not text)");
        let slot = Slot::named(key).ok_or_else(|| format!("colors: unknown slot {key:?}"))?;
        let color = color_of(value).map_err(|error| format!("colors.{key}: {error}"))?;
        palette.set(slot, color);
    }
    Ok((file.name, palette))
}

fn check_name(name: &str) -> Result<(), String> {
    let allowed = |ch: char| ch.is_ascii_alphanumeric() || " -_.".contains(ch);
    if name.is_empty() || name.len() > MAX_NAME || !name.chars().all(allowed) {
        return Err(format!(
            "name: use 1 to {MAX_NAME} letters, digits, spaces, '-', '_' or '.'"
        ));
    }
    let lower = name.to_ascii_lowercase();
    if SETTING_VALUES.contains(&lower.as_str()) || builtin(&lower).is_some() {
        return Err(format!("name: {name:?} is reserved"));
    }
    Ok(())
}

fn color_of(value: &Value) -> Result<Color, String> {
    match value {
        Value::String(text) => {
            color::parse(text).ok_or_else(|| format!("{text:?} is not a colour"))
        }
        Value::Number(number) => number
            .as_u64()
            .and_then(|index| u8::try_from(index).ok())
            .map(Color::Indexed)
            .ok_or_else(|| format!("{number} is not a palette index from 0 to 255")),
        Value::Null
        | Value::Bool(_)
        | Value::Sequence(_)
        | Value::Mapping(_)
        | Value::Tagged(_) => Err("expected a colour; put #rrggbb in quotes".to_owned()),
    }
}

#[cfg(test)]
mod tests;
