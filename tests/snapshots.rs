use base64::{Engine, engine::general_purpose::STANDARD};
use obsidian_markdown_lint_mcp_server::{
    lint::lint_markdown,
    mermaid::{Theme, extract_mermaid_from_svg, render_mermaid_diagrams},
    validate::validate_front_matter,
};
use serde_json::{Map, Value};

const ORIGINAL_RENDER: &str = include_str!("../test-obsidian-vault/original/test-1.md");
const RENDER_SNAPSHOT: &str = include_str!("../test-obsidian-vault/expected/test-1.md");
const FLOWCHART_SVG: &str =
    include_str!("../test-obsidian-vault/attachments/expected/test-1/flowchart-1.svg");
const SEQUENCE_SVG: &str =
    include_str!("../test-obsidian-vault/attachments/expected/test-1/sequence-1.svg");

fn vault_config() -> Map<String, Value> {
    serde_json::from_str(include_str!("../test-obsidian-vault/.markdownlint.json")).unwrap()
}

fn article_schema() -> Value {
    serde_json::from_str(include_str!("../test-obsidian-vault/.schemas/article.json")).unwrap()
}

#[test]
fn render_matches_vault_markdown_paths_and_embedded_source() {
    let result = render_mermaid_diagrams(
        ORIGINAL_RENDER,
        "attachments/expected",
        "Test 1",
        Theme::Default,
        "white",
    )
    .unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.modified_content, RENDER_SNAPSHOT);
    assert_eq!(result.svgs.len(), 2);
    for (svg, (filename, old_svg)) in result.svgs.iter().zip([
        ("flowchart-1.svg", FLOWCHART_SVG),
        ("sequence-1.svg", SEQUENCE_SVG),
    ]) {
        assert_eq!(svg.filename, filename);
        assert_eq!(svg.path, format!("attachments/expected/test-1/{filename}"));
        let current = String::from_utf8(STANDARD.decode(&svg.data).unwrap()).unwrap();
        let old = extract_mermaid_from_svg(old_svg);
        let new = extract_mermaid_from_svg(&current);
        let source = old.source.expect("legacy SVG contains the source");
        assert_eq!(
            old.mermaid_block,
            Some(format!("```mermaid\n{source}\n```"))
        );
        assert_eq!(new.source.as_deref(), Some(source.as_str()));
        assert_eq!(new.mermaid_block, old.mermaid_block);
    }
}

#[test]
fn rendered_vault_note_validates_and_has_the_intended_lint_finding() {
    let result = validate_front_matter(RENDER_SNAPSHOT, &article_schema()).unwrap();
    assert!(result.valid, "{:?}", result.errors);

    let lint = lint_markdown(RENDER_SNAPSHOT, Some(vault_config())).unwrap();
    assert_eq!(lint.errors.len(), 1, "{:?}", lint.errors);
    assert!(lint.errors[0].rule.starts_with("MD001/"));
    assert_eq!(lint.errors[0].line, 32);
}

#[test]
fn lint_fix_matches_the_vault_snapshot() {
    let original = include_str!("../test-obsidian-vault/original/test-2.md");
    let snapshot = include_str!("../test-obsidian-vault/expected/test-2.md");
    let result = lint_markdown(original, Some(vault_config())).unwrap();
    assert!(!result.errors.is_empty());
    assert_eq!(result.fixed_content, snapshot);
    let clean = lint_markdown(snapshot, Some(vault_config())).unwrap();
    assert!(clean.errors.is_empty(), "{:?}", clean.errors);
}

#[test]
fn schema_rejects_the_original_vault_note_and_accepts_the_corrected_note() {
    let original = include_str!("../test-obsidian-vault/original/test-3.md");
    let snapshot = include_str!("../test-obsidian-vault/expected/test-3.md");
    let schema = article_schema();
    let invalid = validate_front_matter(original, &schema).unwrap();
    assert!(!invalid.valid);
    assert!(invalid.errors.len() > 1, "{:?}", invalid.errors);
    let valid = validate_front_matter(snapshot, &schema).unwrap();
    assert!(valid.valid, "{:?}", valid.errors);
}
