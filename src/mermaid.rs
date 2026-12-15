use std::{collections::HashMap, ops::Range};

use base64::{Engine, engine::general_purpose::STANDARD};
use merman_model::css_color::parse_rgba8;
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag};
use roxmltree::Document;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::front_matter::FrontMatter;

const MERMAID_NS: &str = "http://mermaid.js.org/";

#[derive(Clone, Copy, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Default,
    Dark,
    Neutral,
    Forest,
}

#[derive(Debug, Serialize)]
pub struct RenderResult {
    pub modified_content: String,
    pub svgs: Vec<RenderedSvg>,
    pub errors: Vec<RenderIssue>,
}

#[derive(Debug, Serialize)]
pub struct RenderedSvg {
    pub filename: String,
    pub path: String,
    pub byte_length: usize,
    pub data: String,
}

#[derive(Debug, Serialize)]
pub struct RenderIssue {
    pub block_index: usize,
    pub source: String,
    pub error: String,
}

#[derive(Debug, Serialize)]
pub struct ExtractResult {
    pub source: Option<String>,
    pub mermaid_block: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<&'static str>,
}

pub fn render_mermaid_diagrams(
    content: &str,
    attachments_dir: &str,
    document_title: &str,
    theme: Theme,
    background: &str,
) -> Result<RenderResult, String> {
    let body = FrontMatter::split(content).body();
    let body_offset = content.len() - body.len();
    let mut blocks = Parser::new(body)
        .into_offset_iter()
        .filter_map(|(event, range)| match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if info.as_ref() == "mermaid" =>
            {
                mermaid_fence(body, range)
            }
            _ => None,
        })
        .peekable();
    if blocks.peek().is_none() {
        return Ok(RenderResult {
            modified_content: content.into(),
            svgs: Vec::new(),
            errors: Vec::new(),
        });
    }

    let [red, green, blue, alpha] =
        parse_rgba8(background).ok_or("Expected a CSS background color")?;
    let fill = format!("#{red:02X}{green:02X}{blue:02X}");
    let mut render_theme = match theme {
        Theme::Dark => pelago::Theme::dark(),
        Theme::Neutral => pelago::Theme {
            series: [
                "#555555", "#777777", "#999999", "#424242", "#686868", "#888888", "#a6a6a6",
                "#333333",
            ]
            .map(|color| Some(color.into())),
            ..Default::default()
        },
        Theme::Forest => pelago::Theme {
            series: [
                "#357a38", "#4c7b52", "#8b7425", "#236859", "#738742", "#5c8c56", "#925f35",
                "#416344",
            ]
            .map(|color| Some(color.into())),
            ..Default::default()
        },
        Theme::Default => pelago::Theme::default(),
    };
    if alpha == u8::MAX {
        render_theme.bg = Some(fill.clone());
    }
    let slug = slugify(document_title);
    let mut type_counts = HashMap::<String, usize>::new();
    let mut svgs = Vec::new();
    let mut errors = Vec::new();
    let mut modified = String::with_capacity(content.len());
    let mut cursor = 0;

    for (block_index, (range, source)) in blocks.enumerate() {
        let options = pelago::RenderOptions {
            id_prefix: Some(format!("diagram-{slug}-{block_index}")),
            max_width: Some(1250.0),
            links: Some(false),
            images: Some(false),
            theme: render_theme.clone(),
            ..Default::default()
        };
        let rendered = pelago::render(source, &options);
        let family = diagram_type(source, rendered.as_ref().ok().map(|svg| svg.diagram));
        let number = type_counts.entry(family.clone()).or_default();
        *number += 1;

        match rendered
            .map_err(|error| error.to_string())
            .and_then(|svg| embed_source(&svg.svg, source, &fill, alpha))
        {
            Ok(svg) => {
                let filename = format!("{family}-{number}.svg");
                let path = format!("{attachments_dir}/{slug}/{filename}");
                modified.push_str(&content[cursor..body_offset + range.start]);
                modified.push_str(&format!("![{family} diagram {number}]({path})"));
                cursor = body_offset + range.end;
                svgs.push(RenderedSvg {
                    filename,
                    path,
                    byte_length: svg.len(),
                    data: STANDARD.encode(svg),
                });
            }
            Err(error) => errors.push(RenderIssue {
                block_index,
                source: source.into(),
                error,
            }),
        }
    }
    modified.push_str(&content[cursor..]);
    if !svgs.is_empty() {
        modified = FrontMatter::split(&modified).mark_mermaid_source()?;
    }
    Ok(RenderResult {
        modified_content: modified,
        svgs,
        errors,
    })
}

fn mermaid_fence(content: &str, range: Range<usize>) -> Option<(Range<usize>, &str)> {
    // Only replace standalone fences. The Markdown parser keeps examples
    // nested in another fence from being mistaken for diagrams.
    if !content[..range.start].ends_with('\n') && range.start != 0 {
        return None;
    }
    let block = content[range.clone()].trim_end_matches(['\r', '\n']);
    let (opening, body) = block.split_once('\n')?;
    let delimiter_len = opening.bytes().take_while(|byte| *byte == b'`').count();
    if delimiter_len < 3 {
        return None;
    }
    let closing_start = body.rfind('\n').map_or(0, |newline| newline + 1);
    let closing = body[closing_start..].trim_end();
    if closing.len() < delimiter_len || !closing.bytes().all(|byte| byte == b'`') {
        return None;
    }
    Some((
        range.start..range.start + block.len(),
        &body[..closing_start],
    ))
}

fn diagram_type(source: &str, family: Option<&str>) -> String {
    let header = source
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let name = match header.as_str() {
        "graph" => "flowchart",
        "sequencediagram" => "sequence",
        "classdiagram" => "class",
        "statediagram" | "statediagram-v2" => "state",
        "erdiagram" => "er",
        // Keep the filename stem used by earlier releases for diagram headers.
        other
            if other.starts_with(|ch: char| ch.is_ascii_alphabetic())
                && other
                    .bytes()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == b'-') =>
        {
            other
        }
        _ => family.unwrap_or("diagram"),
    };
    name.into()
}

fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut separator = false;
    for ch in title.nfkd().filter(|ch| !is_combining_mark(*ch)) {
        if ch.is_ascii_alphanumeric() {
            if separator && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(ch.to_ascii_lowercase());
            separator = false;
        } else {
            separator = true;
        }
    }
    if slug.is_empty() {
        "untitled".into()
    } else {
        slug
    }
}

fn embed_source(svg: &str, source: &str, fill: &str, alpha: u8) -> Result<String, String> {
    let doc = Document::parse(svg).map_err(|error| format!("Invalid rendered SVG: {error}"))?;
    let root = doc.root_element();
    let first_child = root
        .first_child()
        .ok_or("The renderer produced an empty SVG")?;
    let offset = first_child.range().start;
    let encoded = STANDARD.encode(source);
    let mut output = format!(
        "{}\n<metadata>\n  <mermaid:source xmlns:mermaid=\"{MERMAID_NS}\" encoding=\"base64\">{encoded}</mermaid:source>\n</metadata>",
        &svg[..offset],
    );
    if alpha != 0
        && let Some(view_box) = root.attribute("viewBox")
    {
        let bounds = view_box
            .split_ascii_whitespace()
            .map(str::parse::<f64>)
            .collect::<Result<Vec<_>, _>>();
        if let Ok(bounds) = bounds
            && let [x, y, width, height] = bounds.as_slice()
        {
            let opacity = f64::from(alpha) / f64::from(u8::MAX);
            output.push_str(&format!(
                r#"<rect x="{x}" y="{y}" width="{width}" height="{height}" fill="{fill}" fill-opacity="{opacity}" aria-hidden="true"/>"#
            ));
        }
    }
    output.push_str(&svg[offset..]);
    Ok(output)
}

pub fn extract_mermaid_from_svg(svg: &str) -> ExtractResult {
    let source = Document::parse(svg).ok().and_then(|doc| {
        let root = doc.root_element();
        if !root.has_tag_name("svg") {
            return None;
        }
        let encoded = root
            .children()
            .filter(|node| node.has_tag_name("metadata"))
            .flat_map(|node| node.children())
            .find(|node| {
                node.has_tag_name((MERMAID_NS, "source"))
                    && node.attribute("encoding") == Some("base64")
            })?
            .text()?
            .trim();
        let source = String::from_utf8(STANDARD.decode(encoded).ok()?).ok()?;
        (!source.is_empty()).then_some(source)
    });
    match source {
        Some(source) => ExtractResult {
            mermaid_block: Some(format!("```mermaid\n{source}\n```")),
            source: Some(source),
            error: None,
        },
        None => ExtractResult {
            source: None,
            mermaid_block: None,
            error: Some("No embedded Mermaid source found in SVG metadata"),
        },
    }
}

#[cfg(test)]
#[path = "../tests/unit/mermaid.rs"]
mod tests;
