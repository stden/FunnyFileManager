//! A rule measures a page property, a CSS match count or each matched value.
use super::Page;
use scraper::Selector;
use serde::Deserialize;
use std::io;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rule {
    name: String,
    level: Level,
    #[serde(default)]
    select: Option<String>,
    #[serde(default)]
    attr: Option<String>,
    #[serde(default)]
    metric: Option<Metric>,
    #[serde(default)]
    min: Option<usize>,
    #[serde(default)]
    max: Option<usize>,
    #[serde(default)]
    pattern: Option<String>,
    #[serde(default)]
    hint: String,
    #[serde(skip)]
    compiled_selector: Option<Selector>,
    #[serde(skip)]
    compiled_pattern: Option<regex::Regex>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Level {
    Error,
    Warning,
    Info,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Metric {
    Status,
    Bytes,
    TimeMs,
    Url,
    Header,
}

impl Rule {
    fn selector(&self) -> io::Result<Selector> {
        Selector::parse(self.select.as_deref().unwrap_or_default())
            .map_err(|_error| io::Error::other(format!("Invalid selector in {}", self.name)))
    }

    fn regex(&self) -> io::Result<Option<regex::Regex>> {
        self.pattern
            .as_ref()
            .map(|pattern| {
                regex::RegexBuilder::new(pattern)
                    .size_limit(256 * 1024)
                    .build()
                    .map_err(io::Error::other)
            })
            .transpose()
    }

    pub(super) fn prepare(&mut self) -> io::Result<()> {
        if self.name.trim().is_empty()
            || self.min.unwrap_or(0) > self.max.unwrap_or(usize::MAX)
            || self.select.is_some() == self.metric.is_some()
            || (self.min.is_none() && self.max.is_none() && self.pattern.is_none())
            || (self.metric.is_some()
                && self.attr.is_some() != matches!(self.metric, Some(Metric::Header)))
        {
            return Err(io::Error::other(format!("Invalid rule: {}", self.name)));
        }
        if self.select.is_some() {
            self.compiled_selector = Some(self.selector()?);
        }
        if self.pattern.is_some() && self.select.is_some() && self.attr.is_none() {
            return Err(io::Error::other(
                "Set attr: text or an attribute for pattern checks",
            ));
        }
        if self.pattern.is_some()
            && matches!(
                self.metric,
                Some(Metric::Status | Metric::Bytes | Metric::TimeMs)
            )
        {
            return Err(io::Error::other("Numeric metrics require min or max"));
        }
        self.compiled_pattern = self.regex()?;
        Ok(())
    }

    fn within(&self, n: usize) -> bool {
        (self.min.unwrap_or(0)..=self.max.unwrap_or(usize::MAX)).contains(&n)
    }

    fn number(&self, n: usize) -> (bool, String) {
        (
            self.within(n),
            format!(
                "actual {n}, min {}, max {}",
                self.min.unwrap_or(0),
                self.max.map_or_else(|| "any".to_owned(), |v| v.to_string())
            ),
        )
    }

    pub(super) fn check(&self, page: &Page) -> io::Result<(bool, String)> {
        let pattern = &self.compiled_pattern;
        let valid = |text: &str| {
            self.within(text.chars().count()) && pattern.as_ref().is_none_or(|p| p.is_match(text))
        };
        let result = match self.metric {
            Some(Metric::Status) => self.number(usize::from(page.status)),
            Some(Metric::Bytes) => self.number(page.bytes),
            Some(Metric::TimeMs) => {
                self.number(usize::try_from(page.elapsed_ms).unwrap_or(usize::MAX))
            }
            Some(Metric::Url) => (valid(page.url.as_str()), "URL".to_owned()),
            Some(Metric::Header) => {
                let key = self.attr.as_deref().unwrap_or_default();
                let value = page.headers.get(key).and_then(|v| v.to_str().ok());
                (value.is_some_and(valid), format!("Header {key}"))
            }
            None => self.dom(page, valid)?,
        };
        Ok(result)
    }

    fn dom(&self, page: &Page, valid: impl Fn(&str) -> bool) -> io::Result<(bool, String)> {
        let selector = self
            .compiled_selector
            .as_ref()
            .ok_or_else(|| io::Error::other("Missing selector"))?;
        let nodes = page.html.select(selector);
        let Some(attr) = self.attr.as_deref() else {
            return Ok(self.number(nodes.count()));
        };
        let mut total = 0;
        let mut failed = 0;
        for node in nodes {
            total += 1;
            let ok = if attr == "text" {
                valid(node.text().collect::<String>().trim())
            } else {
                node.attr(attr).is_some_and(|v| valid(v.trim()))
            };
            if !ok {
                failed += 1;
            }
        }
        Ok((
            total > 0 && failed == 0,
            format!("{failed} invalid of {total} matches"),
        ))
    }

    pub(super) fn line(&self, ok: bool, detail: &str) -> String {
        let label = match self.level {
            Level::Error => "ERROR",
            Level::Warning => "WARN",
            Level::Info => "INFO",
        };
        if ok {
            format!("PASS  {} | {detail}", self.name)
        } else {
            format!("{label}  {} | {detail} | {}", self.name, self.hint)
        }
    }
}
