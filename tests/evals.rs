use base64::{Engine, engine::general_purpose::STANDARD};
use obsidian_markdown_lint_mcp_server::{
    lint::lint_markdown,
    mermaid::{Theme, extract_mermaid_from_svg, render_mermaid_diagrams},
    validate::validate_front_matter,
};
use serde_json::json;

const CLEAN: &str = include_str!("evals/fixtures/clean-markdown.md");
const LINT_ERRORS: &str = include_str!("evals/fixtures/lint-errors.md");
const ARTICLE: &str = include_str!("evals/fixtures/valid-article.md");
const INVALID_MEETING: &str = include_str!("evals/fixtures/invalid-meeting.md");
const TECHNICAL: &str = include_str!("evals/fixtures/mermaid-document.md");
const ARTICLE_SCHEMA: &str = include_str!("../.schemas/article.json");
const MEETING_SCHEMA: &str = include_str!("../.schemas/meeting.json");
const TECHNICAL_SCHEMA: &str = include_str!("../.schemas/technical.json");

#[test]
fn detects_heading_skip_and_does_not_add_violations_when_fixing() {
    let result = lint_markdown(LINT_ERRORS, None).unwrap();
    assert!(
        result
            .errors
            .iter()
            .any(|issue| issue.rule == "MD001/heading-increment")
    );
    let rechecked = lint_markdown(&result.fixed_content, None).unwrap();
    assert!(rechecked.errors.len() <= result.errors.len());
}

#[test]
fn clean_markdown_stays_unchanged() {
    let result = lint_markdown(CLEAN, None).unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.fixed_content, CLEAN);
}

#[test]
fn respects_config_and_inline_disables() {
    let disabled = json!({"default":false});
    let result = lint_markdown(LINT_ERRORS, disabled.as_object().cloned()).unwrap();
    assert!(result.errors.is_empty());
    assert_eq!(result.fixed_content, LINT_ERRORS);

    let enabled = json!({"default":false,"heading-increment":true});
    let result = lint_markdown(LINT_ERRORS, enabled.as_object().cloned()).unwrap();
    assert_eq!(result.errors.len(), 1, "{:?}", result.errors);
    assert_eq!(result.errors[0].rule, "MD001/heading-increment");

    let content = "# Heading\n\n<!-- markdownlint-disable MD001 -->\n\n### Subheading\n";
    let result = lint_markdown(content, enabled.as_object().cloned()).unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.fixed_content, content);
}

#[test]
fn validates_article_and_technical_fixtures() {
    for (content, schema) in [(ARTICLE, ARTICLE_SCHEMA), (TECHNICAL, TECHNICAL_SCHEMA)] {
        let result =
            validate_front_matter(content, &serde_json::from_str(schema).unwrap()).unwrap();
        assert!(result.valid, "{:?}", result.errors);
    }
}

#[test]
fn rejects_meeting_without_attendees() {
    let result = validate_front_matter(
        INVALID_MEETING,
        &serde_json::from_str(MEETING_SCHEMA).unwrap(),
    )
    .unwrap();
    assert!(!result.valid);
    assert!(
        result.errors.iter().any(|error| {
            error.path == "(root)" && error.message.contains("required property 'attendees'")
        }),
        "{:?}",
        result.errors
    );
}

#[test]
fn validates_nested_values_formats_and_local_refs() {
    let schema = json!({
        "type":"object",
        "required":["people"],
        "properties":{"people":{"type":"array","items":{"$ref":"#/definitions/person"}}},
        "definitions":{"person":{
            "type":"object",
            "properties":{"role":{"enum":["author"]},"date":{"type":"string","format":"date"}}
        }}
    });
    let result = validate_front_matter(
        "\u{feff}---\r\npeople:\r\n  - role: reader\r\n    date: '2026-02-30'\r\n---\r\n# Test\r\n",
        &schema,
    )
    .unwrap();
    assert!(!result.valid);
    assert!(
        result
            .errors
            .iter()
            .any(|error| error.path == "/people/0/role")
    );
    assert!(
        result
            .errors
            .iter()
            .any(|error| error.path == "/people/0/date" && error.message.contains("format"))
    );
}

#[test]
fn handles_missing_malformed_and_empty_front_matter() {
    let schema = json!({"type":"object"});
    for content in [
        "",
        "# Test\n",
        "---\n---\n\n# Test\n",
        "---\n# comment\n---\n",
    ] {
        assert!(validate_front_matter(content, &schema).unwrap().valid);
    }
    assert!(validate_front_matter("---\nfoo: [\n---\n", &schema).is_err());
}

#[test]
fn reports_invalid_or_external_schemas() {
    for schema in [
        json!({"type": "unknown"}),
        json!({"$ref":"https://example.com/schema.json"}),
        json!({"$ref":"file:///never-read.json"}),
    ] {
        let result = validate_front_matter("# Test\n", &schema).unwrap();
        assert!(!result.valid);
        assert_eq!(result.errors[0].path, "");
        assert!(result.errors[0].message.starts_with("Invalid schema: "));
    }
}

#[test]
fn c4_exports_include_both_connectors_and_the_title() {
    let source = concat!(
        "C4Container\n",
        "  title Museum booking\n",
        "  Person(visitor, \"Visitor\")\n",
        "  System_Boundary(museum, \"Booking system\") {\n",
        "    Container(ui, \"Booking console\", \"Web\")\n",
        "    Container(api, \"Booking API\", \"Rust\")\n",
        "  }\n",
        "  Rel(visitor, ui, \"Browses\")\n",
        "  Rel(ui, api, \"Requests seats\")\n",
    );
    let content = format!("```mermaid\n{source}```\n");
    let result =
        render_mermaid_diagrams(&content, "attachments", "C4", Theme::Default, "white").unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    let svg = String::from_utf8(STANDARD.decode(&result.svgs[0].data).unwrap()).unwrap();
    let document = roxmltree::Document::parse(&svg).unwrap();
    for id in ["visitor-ui", "ui-api"] {
        let edge = document
            .descendants()
            .find(|node| {
                node.attribute("class") == Some("pele-edge")
                    && node.attribute("data-id") == Some(id)
            })
            .unwrap();
        assert!(
            edge.children()
                .any(|node| node.has_tag_name("path") && node.attribute("d").is_some())
        );
    }
    let title = document
        .descendants()
        .find(|node| node.attribute("class") == Some("pele-title"))
        .unwrap();
    assert!(
        title
            .descendants()
            .any(|node| node.is_text() && node.text() == Some("Museum booking"))
    );
    assert_eq!(
        extract_mermaid_from_svg(&svg).source.as_deref(),
        Some(source)
    );
}

#[test]
fn block_diagrams_route_diagonal_connections_through_grid_gaps() {
    let source = concat!(
        "block\n",
        "  columns 3\n",
        "  desk[\"Ticket desk\"] console[\"Booking console\"]:2\n",
        "  space queue[\"Reservation queue\"] store[(\"Booking store\")]\n",
        "  desk --> queue\n",
        "  console --> store\n",
        "  queue --> store\n",
    );
    let content = format!("```mermaid\n{source}```\n");
    let result =
        render_mermaid_diagrams(&content, "attachments", "Block", Theme::Default, "white").unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    let svg = String::from_utf8(STANDARD.decode(&result.svgs[0].data).unwrap()).unwrap();
    let document = roxmltree::Document::parse(&svg).unwrap();
    let route = document
        .descendants()
        .find(|node| node.attribute("data-id") == Some("1-desk-queue"))
        .unwrap()
        .children()
        .find(|node| node.has_tag_name("path"))
        .unwrap()
        .attribute("d")
        .unwrap();
    let mut points = route
        .split(['M', 'L', 'C', 'Q'])
        .filter(|coords| !coords.is_empty());
    let start = points.next().unwrap();
    let first_leg = points.next().unwrap();
    assert_eq!(
        start.split([',', ' ']).next(),
        first_leg.split([',', ' ']).next(),
        "the connector should leave the first block vertically: {route}"
    );
    assert_eq!(
        extract_mermaid_from_svg(&svg).source.as_deref(),
        Some(source)
    );
}

#[test]
fn agentflow_group_title_sits_inside_the_upper_left_corner() {
    let content = "```mermaid\nagentflow-beta TB\n  flow editor[\"Exhibit editor\"]\n    A[Draft] --> B[Review]\n  end\n```\n";
    let result =
        render_mermaid_diagrams(content, "attachments", "Agentflow", Theme::Default, "white")
            .unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    let svg = String::from_utf8(STANDARD.decode(&result.svgs[0].data).unwrap()).unwrap();
    let document = roxmltree::Document::parse(&svg).unwrap();
    let group = document
        .descendants()
        .find(|node| node.attribute("data-id") == Some("editor"))
        .unwrap();
    let frame = group
        .children()
        .find(|node| node.has_tag_name("rect"))
        .unwrap();
    let label = group
        .children()
        .find(|node| node.attribute("class") == Some("pele-cluster-label"))
        .unwrap();
    let x = frame.attribute("x").unwrap().parse::<f64>().unwrap();
    let y = frame.attribute("y").unwrap().parse::<f64>().unwrap();
    let width = frame.attribute("width").unwrap().parse::<f64>().unwrap();
    let height = frame.attribute("height").unwrap().parse::<f64>().unwrap();
    let label_x = label.attribute("x").unwrap().parse::<f64>().unwrap();
    let label_y = label.attribute("y").unwrap().parse::<f64>().unwrap();
    assert!(label_x > x && label_x < x + width / 2.0);
    assert!(label_y > y && label_y < y + height / 2.0);
    assert_eq!(label.text(), Some("Exhibit editor"));
}

#[test]
fn venn_places_the_third_circle_below_and_wraps_overlap_labels() {
    let content = include_str!("../test-obsidian-vault/mermaid/venn/venn.md");
    let result =
        render_mermaid_diagrams(content, "attachments", "Venn", Theme::Default, "white").unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.svgs[0].path, "attachments/venn/venn-1.svg");
    let svg = String::from_utf8(STANDARD.decode(&result.svgs[0].data).unwrap()).unwrap();
    let document = roxmltree::Document::parse(&svg).unwrap();
    let center_y = |id| {
        document
            .descendants()
            .find(|node| node.has_tag_name("circle") && node.attribute("data-id") == Some(id))
            .unwrap()
            .attribute("cy")
            .unwrap()
            .parse::<f64>()
            .unwrap()
    };
    assert!(center_y("Durable") > center_y("Accessible"));
    assert!(center_y("Durable") > center_y("Affordable"));
    assert!(
        document
            .descendants()
            .filter(|node| node.has_tag_name("text"))
            .any(|node| {
                node.children()
                    .filter(|child| child.has_tag_name("tspan"))
                    .filter_map(|child| child.text())
                    .eq(["Shared", "priorities"])
            })
    );
}

#[test]
fn leaves_documents_without_completed_mermaid_fences_unchanged() {
    for content in [
        ARTICLE,
        "````markdown\n```mermaid\nflowchart TD\nA --> B\n```\n````\n",
        "```mermaid\nflowchart TD\n  A --> B\n",
    ] {
        let result =
            render_mermaid_diagrams(content, "attachments", "Test", Theme::Default, "white")
                .unwrap();
        assert_eq!(result.modified_content, content);
        assert!(result.svgs.is_empty());
        assert!(result.errors.is_empty());
    }
}

#[test]
fn renders_both_diagrams_in_the_technical_fixture() {
    let result = render_mermaid_diagrams(
        TECHNICAL,
        "attachments",
        "System Architecture Overview",
        Theme::Default,
        "white",
    )
    .unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.svgs.len(), 2);
    assert!(
        result
            .modified_content
            .contains("attachments/system-architecture-overview/")
    );
    assert!(
        result
            .modified_content
            .contains("mermaid_svg_source: base64-embedded")
    );
    assert!(!result.modified_content.contains("```mermaid"));
}

#[test]
fn replaces_duplicate_blocks_in_order_and_keeps_failed_blocks() {
    let source = "flowchart LR\r\n  A --> B\r\n";
    let valid = format!("```mermaid\r\n{source}```");
    let invalid = "```mermaid\r\nthis is not Mermaid\r\n```";
    let content = format!("{valid}\r\n\r\n{invalid}\r\n\r\n{valid}\r\n");
    let result =
        render_mermaid_diagrams(&content, "assets", "Café Menu", Theme::Dark, "transparent")
            .unwrap();
    assert_eq!(result.errors.len(), 1, "{:?}", result.errors);
    assert_eq!(result.errors[0].block_index, 1);
    assert_eq!(result.errors[0].source, "this is not Mermaid\r\n");
    assert_eq!(result.svgs.len(), 2);
    assert_eq!(result.svgs[0].path, "assets/cafe-menu/flowchart-1.svg");
    assert_eq!(result.svgs[1].path, "assets/cafe-menu/flowchart-2.svg");
    assert!(result.modified_content.contains(invalid));
    assert!(
        result
            .modified_content
            .starts_with("---\r\nmermaid_svg_source: base64-embedded\r\n---\r\n")
    );
    let svg = String::from_utf8(STANDARD.decode(&result.svgs[0].data).unwrap()).unwrap();
    let recovered = extract_mermaid_from_svg(&svg);
    assert_eq!(recovered.source.as_deref(), Some(source));
}

#[test]
fn keeps_front_matter_when_all_blocks_fail() {
    let content = "---\ntitle: Test\n---\n\n```mermaid\nnot a diagram\n```\n";
    let result =
        render_mermaid_diagrams(content, "attachments", "Test", Theme::Neutral, "white").unwrap();
    assert_eq!(result.modified_content, content);
    assert!(result.svgs.is_empty());
    assert_eq!(result.errors.len(), 1);
}

#[test]
fn replaces_existing_front_matter_marker_and_uses_untitled_slug() {
    let content = "---\nmermaid_svg_source: old\ntitle: Test\n---\n\n```mermaid\nsequenceDiagram\n  A->>B: Hello\n```\n";
    let result =
        render_mermaid_diagrams(content, "attachments", "你好", Theme::Forest, "#fff").unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(result.svgs[0].path, "attachments/untitled/sequence-1.svg");
    assert_eq!(
        result
            .modified_content
            .matches("mermaid_svg_source:")
            .count(),
        1
    );
    let schema = json!({"properties": {"mermaid_svg_source":{"const":"base64-embedded"}}});
    assert!(
        validate_front_matter(&result.modified_content, &schema)
            .unwrap()
            .valid
    );
}

#[test]
fn rendering_preserves_an_existing_source_marker_and_front_matter_comments() {
    let front_matter = "\u{feff}---\n# Keep this comment\nmermaid_svg_source: 'base64-embedded'\ntitle: Ticket desk\n---\n";
    let content = format!("{front_matter}\n```mermaid\nflowchart LR\nA --> B\n```\n");
    let result = render_mermaid_diagrams(
        &content,
        "attachments",
        "Ticket desk",
        Theme::Default,
        "white",
    )
    .unwrap();
    assert!(result.errors.is_empty());
    assert_eq!(result.svgs.len(), 1);
    assert!(result.modified_content.starts_with(front_matter));
}

#[test]
fn rejects_missing_or_malformed_embedded_source() {
    for svg in [
        "",
        "<html/>",
        "<svg><metadata/></svg>",
        "<svg><metadata><m:source xmlns:m=\"http://mermaid.js.org/\" encoding=\"base64\"/></metadata></svg>",
        "<svg><metadata><mermaid:source xmlns:mermaid=\"http://mermaid.js.org/\" encoding=\"base64\">%%%invalid</mermaid:source></metadata></svg>",
    ] {
        let result = extract_mermaid_from_svg(svg);
        assert!(result.source.is_none());
        assert!(result.mermaid_block.is_none());
        assert!(result.error.is_some());
    }
}

#[test]
fn extracts_source_with_sensitive_whitespace_and_xml_characters() {
    let source = "sequenceDiagram\n    Alice->>Bob: A & B < C\n    note right of Bob: important\n";
    let svg = format!(
        "<svg><metadata><m:source xmlns:m=\"http://mermaid.js.org/\" encoding=\"base64\">{}</m:source></metadata></svg>",
        STANDARD.encode(source)
    );
    let result = extract_mermaid_from_svg(&svg);
    assert_eq!(result.source.as_deref(), Some(source));
    assert_eq!(
        result.mermaid_block,
        Some(format!("```mermaid\n{source}\n```"))
    );
    assert!(result.error.is_none());
}
