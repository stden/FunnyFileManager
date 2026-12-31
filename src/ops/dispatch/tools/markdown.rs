//! `CommonMark` preview and local browser printing share the same inert HTML.
use crate::{command::Tool, models::App, status::Status};
use pulldown_cmark::{html, Event, Options, Parser};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};

fn render(text: &str) -> String {
    let mut output = String::from(include_str!("markdown/header.html"));
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES;
    let events = Parser::new_ext(text, options).map(|event| match event {
        Event::Html(content) | Event::InlineHtml(content) => Event::Text(content),
        other => other,
    });
    html::push_html(&mut output, events);
    output.push_str("</article></body></html>");
    output
}

pub(super) fn open(app: &mut App, tool: Tool) -> io::Result<()> {
    let panel = app.get_active_panel_ref();
    if panel.kind.is_netbox() {
        return Err(io::Error::other("Choose a local Markdown file"));
    }
    let (path, pdf) = match tool {
        Tool::Markdown(path) => (path, false),
        Tool::Pdf(path) => (path, true),
        _ => return Err(io::Error::other("Expected Markdown or PDF")),
    };
    let source = if path.is_empty() {
        panel.selected_path()
    } else {
        Some(panel.path.join(path))
    }
    .ok_or_else(|| io::Error::other("Select a Markdown file"))?;
    let ext = source.extension().unwrap_or_default();
    if !ext.eq_ignore_ascii_case("md") && !ext.eq_ignore_ascii_case("markdown") {
        return Err(io::Error::other("Expected .md or .markdown"));
    }
    let body = render(&crate::fileload::read_small_file(&source, "Markdown")?);
    let output = if pdf {
        print_pdf(&source, &body)?
    } else {
        preview(&body)?
    };
    app.set_status(Status::CommandOutput(format!(
        "Markdown: {}",
        output.display()
    )));
    Ok(())
}

fn preview(body: &str) -> io::Result<PathBuf> {
    let mut file = tempfile::Builder::new()
        .prefix("ffm-preview-")
        .suffix(".html")
        .tempfile()?;
    file.write_all(body.as_bytes())?;
    let (_, path) = file.keep().map_err(|error| error.error)?;
    launch(&path)?;
    Ok(path)
}

#[cfg(all(windows, not(test)))]
fn launch(path: &Path) -> io::Result<()> {
    crate::platform::open_associated(path)
}

#[cfg(any(not(windows), test))]
fn launch(path: &Path) -> io::Result<()> {
    #[cfg(test)]
    const OPENER: &str = "true";
    #[cfg(not(test))]
    const OPENER: &str = if cfg!(target_os = "macos") {
        "/usr/bin/open"
    } else {
        "/usr/bin/xdg-open"
    };
    launch_with(OPENER, path)
}

#[cfg(any(not(windows), test))]
fn launch_with(opener: &str, path: &Path) -> io::Result<()> {
    let mut command = Command::new(opener);
    command.arg(path);
    let result = crate::ops::menu::process::capture(&mut command)?;
    if !result.status.success() {
        return Err(io::Error::other("Cannot open HTML preview"));
    }
    Ok(())
}

fn browser() -> io::Result<PathBuf> {
    #[cfg(windows)]
    let paths = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .flat_map(|base| {
            [
                "Microsoft/Edge/Application/msedge.exe",
                "Google/Chrome/Application/chrome.exe",
            ]
            .map(|p| base.join(p))
        });
    #[cfg(not(windows))]
    let paths = [
        "/usr/bin/chromium",
        "/usr/bin/google-chrome",
        "/usr/bin/chromium-browser",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ]
    .map(PathBuf::from);
    find_browser(paths)
}

fn find_browser<I>(paths: I) -> io::Result<PathBuf>
where
    I: IntoIterator<Item = PathBuf>,
{
    paths
        .into_iter()
        .find(|p| p.is_file())
        .ok_or_else(|| io::Error::other("PDF printing needs Edge, Chromium or Chrome"))
}

fn print_page(browser: &Path, address: &reqwest::Url, pdf: &Path, dir: &Path) -> io::Result<()> {
    let mut command = Command::new(browser);
    command
        .args([
            "--headless",
            "--disable-extensions",
            "--disable-background-networking",
            "--no-first-run",
            "--no-pdf-header-footer",
        ])
        .arg(format!("--user-data-dir={}", dir.join("browser").display()))
        .arg(format!("--print-to-pdf={}", pdf.display()))
        .arg(address.as_str());
    let result = crate::ops::menu::process::capture_with_timeout(
        &mut command,
        std::time::Duration::from_secs(30),
        dir,
    )?;
    if !result.status.success() || !pdf.is_file() {
        return Err(io::Error::other("Browser did not produce a PDF"));
    }
    Ok(())
}

fn print_pdf(source: &Path, body: &str) -> io::Result<PathBuf> {
    print_pdf_with(source, body, browser)
}

fn print_pdf_with(
    source: &Path,
    body: &str,
    locate_browser: impl FnOnce() -> io::Result<PathBuf>,
) -> io::Result<PathBuf> {
    let output = source.with_extension("pdf");
    if output.try_exists()? {
        return Err(io::Error::other("Destination PDF already exists"));
    }
    let root = source
        .parent()
        .ok_or_else(|| io::Error::other("Missing destination"))?;
    let exe = locate_browser()?;
    let temp = tempfile::tempdir()?;
    let page = temp.path().join("page.html");
    std::fs::write(&page, body)?;
    let address = reqwest::Url::from_file_path(&page).or(Err(io::ErrorKind::InvalidInput))?;
    let pdf = temp.path().join("page.pdf");
    print_page(&exe, &address, &pdf, temp.path())?;
    let mut file = tempfile::NamedTempFile::new_in(root)?;
    std::fs::copy(pdf, file.path())?;
    file.flush()?;
    file.persist_noclobber(&output).map_err(io::Error::other)?;
    Ok(output)
}

#[cfg(test)]
mod tests;
