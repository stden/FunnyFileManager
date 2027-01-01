//! Render formatting without executing embedded HTML.
use super::*;

#[test]
fn test_preview_persists_rendered_unicode_as_html() {
    let body = render("# Пример\n\n**важно**");
    let path = preview(&body).unwrap();
    let html = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(path.extension().unwrap(), "html");
    assert!(html.contains("<strong>важно</strong>"));
    assert_eq!(html, body);
}

#[test]
fn test_markdown_rejects_wrong_extension_missing_source_and_pdf_collision() {
    let temp = tempfile::tempdir().unwrap();
    let panel = crate::models::Panel::new(temp.path().to_owned()).unwrap();
    let mut app = App::with_panels(panel.clone(), panel);
    std::fs::write(temp.path().join("notes.txt"), "hello").unwrap();
    std::fs::write(temp.path().join("notes.MARKDOWN"), "# Heading").unwrap();
    let output = temp.path().join("notes.pdf");
    std::fs::write(&output, "original").unwrap();
    assert!(open(&mut app, Tool::Markdown("notes.txt".into())).is_err());
    assert!(open(&mut app, Tool::Markdown("missing.md".into())).is_err());
    assert!(open(&mut app, Tool::Pdf("notes.MARKDOWN".into())).is_err());
    assert_eq!(std::fs::read_to_string(output).unwrap(), "original");
}
#[test]
fn renders_tables_and_escapes_active_markup() {
    let result = render("# Title\n\n| A |\n|---|\n| text |\n\n<script>alert(1)</script>");
    assert!(result.contains("<h1>Title</h1>"));
    assert!(result.contains("<table>"));
    assert!(!result.contains("<script>"));
    assert!(result.contains("default-src 'none'"));
}
#[test]
fn never_overwrites_a_pdf() {
    let dir = tempfile::tempdir().unwrap();
    let pdf = dir.path().join("test.pdf");
    std::fs::write(&pdf, "existing").unwrap();
    assert!(print_pdf(&dir.path().join("test.md"), "").is_err());
    assert_eq!(std::fs::read_to_string(pdf).unwrap(), "existing");
}

#[test]
fn open_validates_panel_tool_and_selection() {
    let temp = tempfile::tempdir().unwrap();
    let panel = crate::models::Panel::new(temp.path().to_owned()).unwrap();
    let mut app = App::with_panels(panel.clone(), panel);
    assert!(open(&mut app, Tool::Markdown(String::new())).is_err());
    assert!(open(&mut app, Tool::Debug).is_err());

    std::fs::write(temp.path().join("ok.md"), "# Heading").unwrap();
    let panel = crate::models::Panel::new(temp.path().to_owned()).unwrap();
    let mut selected_app = App::with_panels(panel.clone(), panel);
    assert!(selected_app.left_panel.select_named("ok.md"));
    open(&mut selected_app, Tool::Markdown(String::new())).unwrap();
    assert!(selected_app.status_text().starts_with("Markdown: "));

    crate::ops::sessions::open(&mut selected_app);
    assert!(open(&mut selected_app, Tool::Markdown("ok.md".into())).is_err());
}

#[test]
fn launch_and_browser_lookup_report_errors_cleanly() {
    let temp = tempfile::tempdir().unwrap();
    let missing = temp.path().join("missing-browser");
    let present = temp.path().join("fake-browser");
    std::fs::write(&present, "").unwrap();
    assert!(find_browser([missing]).is_err());
    assert_eq!(
        find_browser([present]).unwrap(),
        temp.path().join("fake-browser")
    );
    drop(browser());
    let html = temp.path().join("out.html");
    std::fs::write(&html, "").unwrap();
    assert!(launch_with("false", &html).is_err());
}

#[cfg(unix)]
#[test]
fn print_pdf_with_runs_browser_script_and_handles_failures() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("doc.md");
    let ok_script = dir.path().join("ok.sh");
    let fail_script = dir.path().join("fail.sh");
    std::fs::write(
        &ok_script,
        "#!/bin/sh\nfor a in \"$@\"; do case \"$a\" in --print-to-pdf=*) echo PDF > \"${a#--print-to-pdf=}\";; esac; done\n",
    )
    .unwrap();
    std::fs::write(&fail_script, "#!/bin/sh\nexit 1\n").unwrap();
    for p in [&ok_script, &fail_script] {
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert!(print_pdf_with(Path::new(""), "", || Ok(ok_script.clone())).is_err());
    assert!(print_pdf_with(&md, "<h1>fail</h1>", || Ok(fail_script.clone())).is_err());
    let pdf = print_pdf_with(&md, "<h1>ok</h1>", || Ok(ok_script.clone())).unwrap();
    assert_eq!(std::fs::read_to_string(pdf).unwrap(), "PDF\n");
}

#[cfg(windows)]
#[test]
fn print_pdf_runs_an_isolated_browser_fixture() {
    use crate::test_support::write_executable;
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("doc.md");
    let exe = dir.path().join("browser.cmd");
    write_executable(&exe, b"@exit /b 1\r\n").unwrap();
    assert!(print_pdf_with(Path::new(""), "", || Ok(exe.clone())).is_err());
    let error = print_pdf_with(&md, "<p>fail</p>", || Ok(exe.clone())).unwrap_err();
    assert_eq!(error.to_string(), "Browser did not produce a PDF");
    // Parse the browser command as arguments, including paths containing spaces.
    std::fs::write(
        dir.path().join("browser.py"),
        r#"import pathlib, sys
destination = next(a.split("=", 1)[1] for a in sys.argv if a.startswith("--print-to-pdf="))
pathlib.Path(destination).write_bytes(b"PDF")
"#,
    )
    .unwrap();
    write_executable(&exe, b"@python \"%~dp0browser.py\" %*\r\n").unwrap();
    let pdf = print_pdf_with(&md, "<p>ok</p>", || Ok(exe.clone())).unwrap();
    assert_eq!(std::fs::read(pdf).unwrap(), b"PDF");
}
