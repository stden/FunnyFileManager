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
