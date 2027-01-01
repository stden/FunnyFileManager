//! Declarative SEO audits. External content is data, never a command or script.
use reqwest::{blocking::Client, Url};
use scraper::Html;
use serde::Deserialize;
use std::{
    io::{self, Read},
    path::Path,
    time::{Duration, Instant},
};
mod rule;
use rule::Rule;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Audit {
    version: u8,
    pages: Vec<String>,
    rules: Vec<Rule>,
    #[serde(default = "timeout")]
    timeout_ms: u64,
}

const fn timeout() -> u64 {
    5000
}

struct Page {
    html: Html,
    status: u16,
    elapsed_ms: u128,
    bytes: usize,
    headers: reqwest::header::HeaderMap,
    url: Url,
}

fn parse(text: &str) -> io::Result<Audit> {
    let mut audit: Audit = serde_norway::from_str(text).map_err(io::Error::other)?;
    if audit.version != 1
        || !(1..=20).contains(&audit.pages.len())
        || !(1..=128).contains(&audit.rules.len())
        || !(100..=15000).contains(&audit.timeout_ms)
    {
        return Err(io::Error::other(
            "Expected version 1, 1..20 pages, 1..128 rules, timeout_ms 100..15000",
        ));
    }
    for rule in &mut audit.rules {
        rule.prepare()?;
    }
    for page in &audit.pages {
        url(page)?;
    }
    Ok(audit)
}

fn url(input: &str) -> io::Result<Url> {
    let url = Url::parse(input).map_err(io::Error::other)?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(io::Error::other("Expected HTTP(S) URL without credentials"));
    }
    Ok(url)
}

const LIMIT: u64 = 2 * 1024 * 1024;
fn fetch(client: &Client, url: Url, timeout: Duration) -> io::Result<Page> {
    let start = Instant::now();
    let response = client
        .get(url.clone())
        .timeout(timeout)
        .send()
        .map_err(|error| io::Error::other(error.without_url()))?;
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    let mut body = Vec::new();
    response.take(LIMIT + 1).read_to_end(&mut body)?;
    if body.len() > 2 * 1024 * 1024 {
        return Err(io::Error::other("Page exceeds 2 MiB"));
    }
    let elapsed_ms = start.elapsed().as_millis();
    let text = std::str::from_utf8(&body).map_err(io::Error::other)?;
    Ok(Page {
        html: Html::parse_document(text),
        status,
        elapsed_ms,
        bytes: body.len(),
        headers,
        url,
    })
}

pub(super) fn run(path: &Path) -> io::Result<Vec<String>> {
    run_with_budget(path, Duration::from_secs(15))
}

fn run_with_budget(path: &Path, budget: Duration) -> io::Result<Vec<String>> {
    let config = parse(&crate::fileload::read_small_file(path, "SEO rules")?)?;
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("FunnyFileManager-SEO/1")
        .build()
        .map_err(io::Error::other)?;
    let start = Instant::now();
    let mut lines = Vec::new();
    for target in &config.pages {
        let remaining = budget.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            lines.push("Time limit reached. Remaining pages skipped.".to_owned());
            break;
        }
        let mut address = url(target)?;
        let result = fetch(
            &client,
            address.clone(),
            remaining.min(Duration::from_millis(config.timeout_ms)),
        );
        address.set_query(None);
        address.set_fragment(None);
        lines.push(format!("--- {address}"));
        match result {
            Ok(page) => lines.extend(report(&config.rules, &page)?),
            Err(error) => lines.push(format!("ERROR  {error}")),
        }
    }
    Ok(lines)
}

fn report(rules: &[Rule], page: &Page) -> io::Result<Vec<String>> {
    let mut lines = Vec::new();
    let mut passed = 0;
    for rule in rules {
        let (ok, detail) = rule.check(page)?;
        if ok {
            passed += 1;
        }
        lines.push(rule.line(ok, &detail));
    }
    lines.insert(
        0,
        format!(
            "{passed}/{} passed | HTTP {} | {} bytes | {} ms",
            rules.len(),
            page.status,
            page.bytes,
            page.elapsed_ms
        ),
    );
    Ok(lines)
}

#[cfg(test)]
mod tests;
