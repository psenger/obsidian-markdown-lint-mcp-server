use std::{fs, path::Path, process::Stdio, time::Duration};

use base64::{Engine, engine::general_purpose::STANDARD};
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag};
use roxmltree::Document;
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{ChildStdin, ChildStdout, Command},
    time::timeout,
};

const SVG_NS: &str = "http://www.w3.org/2000/svg";

struct Mcp {
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    request_id: u64,
}

impl Mcp {
    async fn send(&mut self, message: Value) {
        self.input
            .write_all(format!("{message}\n").as_bytes())
            .await
            .unwrap();
    }

    async fn request(&mut self, method: &str, params: Value) -> Value {
        self.request_id += 1;
        self.send(json!({
            "jsonrpc": "2.0", "id": self.request_id, "method": method, "params": params,
        }))
        .await;
        let mut line = String::new();
        assert_ne!(
            self.output.read_line(&mut line).await.unwrap(),
            0,
            "{method}"
        );
        let response: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(response["id"], self.request_id, "{response}");
        assert!(response.get("error").is_none(), "{response}");
        response["result"].clone()
    }

    async fn tool(&mut self, name: &str, arguments: Value) -> Value {
        let result = self
            .request(
                "tools/call",
                json!({ "name": name, "arguments": arguments }),
            )
            .await;
        assert_ne!(result["isError"], true, "{name}: {result}");
        serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap()
    }
}

fn mermaid_sources(note: &str) -> Vec<&str> {
    Parser::new(note)
        .into_offset_iter()
        .filter_map(|(event, range)| match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if info.as_ref() == "mermaid" =>
            {
                let (_, body) = note[range]
                    .trim_end_matches(['\r', '\n'])
                    .split_once('\n')
                    .unwrap();
                let (source, closing) = body.rsplit_once('\n').unwrap();
                assert_eq!(
                    closing.trim_end(),
                    "```",
                    "Gallery Mermaid fences must be closed"
                );
                Some(&body[..source.len() + 1])
            }
            _ => None,
        })
        .collect()
}

fn image_paths(note: &str) -> Vec<String> {
    Parser::new(note)
        .filter_map(|event| match event {
            Event::Start(Tag::Image { dest_url, .. }) => Some(dest_url.into_string()),
            _ => None,
        })
        .collect()
}

fn generated_path(expected: &str) -> String {
    if expected == "./expected.svg" {
        return "./generated.svg".into();
    }
    let name = expected
        .strip_prefix("./expected/")
        .expect("approved file path");
    assert!(
        name.ends_with(".svg") && !name.contains(['/', '\\']),
        "invalid approved SVG name: {name}"
    );
    format!("./generated/{name}")
}

fn svg_root(svg: &str) -> Document<'_> {
    let document = Document::parse(svg).expect("SVG must be valid XML");
    let root = document.root_element();
    assert!(root.has_tag_name((SVG_NS, "svg")) && root.attribute("viewBox").is_some());
    document
}

#[tokio::test]
async fn refresh_obsidian_mermaid_gallery() {
    timeout(Duration::from_secs(90), async {
        let vault = Path::new(env!("CARGO_MANIFEST_DIR")).join("test-obsidian-vault");
        let gallery = vault.join("mermaid");
        let index = fs::read_to_string(vault.join("Mermaid Gallery.md")).unwrap();
        let index_links: Vec<_> = Parser::new(&index)
            .filter_map(|event| match event {
                Event::Start(Tag::Link { dest_url, .. }) if !dest_url.starts_with("mermaid/generated/") => {
                    Some(dest_url.into_string())
                }
                _ => None,
            })
            .collect();
        let mut fixtures = fs::read_dir(&gallery)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_dir() && path.file_name().unwrap() != "generated")
            .collect::<Vec<_>>();
        fixtures.sort();
        assert_eq!(fixtures.len(), index_links.len());
        assert!(!fixtures.is_empty());

        let mut server = Command::new(env!("CARGO_BIN_EXE_obsidian-markdown-lint-mcp-server"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut mcp = Mcp {
            input: server.stdin.take().unwrap(),
            output: BufReader::new(server.stdout.take().unwrap()),
            request_id: 0,
        };
        let init = mcp.request("initialize", json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": { "name": "mermaid-gallery-test", "version": "1" },
        })).await;
        assert_eq!(init["serverInfo"]["name"], "obsidian-markdown-lint-mcp-server");
        mcp.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).await;

        let mut outputs = Vec::new();
        let mut changes = Vec::new();
        for fixture in fixtures {
            let name = fixture.file_name().unwrap().to_str().unwrap();
            let note_link = format!("mermaid/{name}/{name}.md");
            assert!(index_links.contains(&note_link), "Missing index link: {note_link}");
            let note = fs::read_to_string(vault.join(&note_link)).unwrap();
            let sources = mermaid_sources(&note);
            assert!(!sources.is_empty(), "{note_link}");
            let images = image_paths(&note);
            assert_eq!(images.len(), 2 * sources.len(), "{note_link}");

            let result = mcp.tool("render_mermaid_diagrams", json!({
                "content": note, "attachments_dir": "mcp-output", "document_title": name,
            })).await;
            assert!(result["errors"].as_array().unwrap().is_empty(), "{note_link}: {}", result["errors"]);
            let svgs = result["svgs"].as_array().unwrap();
            assert_eq!(svgs.len(), sources.len(), "{note_link}");
            let exported_images: Vec<_> = image_paths(result["modified_content"].as_str().unwrap())
                .into_iter().filter(|path| path.starts_with("mcp-output/")).collect();
            assert_eq!(exported_images.len(), sources.len(), "{note_link}");

            for (index, (current, source)) in svgs.iter().zip(sources).enumerate() {
                assert_eq!(current["path"], exported_images[index], "{note_link}");
                let approved_link = &images[2 * index];
                let fresh_link = generated_path(approved_link);
                assert_eq!(images[2 * index + 1], fresh_link, "{note_link}");
                let approved = fs::read_to_string(fixture.join(approved_link)).unwrap();
                svg_root(&approved);
                let original = mcp.tool("extract_mermaid_from_svg", json!({"svg_content": approved})).await;
                assert_eq!(original["source"], source, "{note_link}: approved SVG source changed");

                let fresh = STANDARD.decode(current["data"].as_str().unwrap()).unwrap();
                assert_eq!(Some(fresh.len() as u64), current["byte_length"].as_u64());
                let fresh = String::from_utf8(fresh).unwrap();
                svg_root(&fresh);
                let recovered = mcp.tool("extract_mermaid_from_svg", json!({"svg_content": fresh})).await;
                assert_eq!(recovered["source"], source, "{note_link}: generated SVG source changed");
                if fresh != approved {
                    changes.push(format!("- [{name} · diagram {}](../../{note_link})\n", index + 1));
                }
                outputs.push((fixture.join(fresh_link), fresh));
            }
        }
        drop(mcp);
        assert!(server.wait().await.unwrap().success());
        for (path, svg) in &outputs {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, svg).unwrap();
        }

        let status = gallery.join("generated/comparison.md");
        fs::create_dir_all(status.parent().unwrap()).unwrap();
        let mut report = format!(
            "# Comparison status\n\n[Mermaid Gallery](../../Mermaid%20Gallery.md)\n\n{} of {} generated SVGs differ from the approved SVG files. Open each fixture in Obsidian to review the difference.\n\n",
            changes.len(), outputs.len()
        );
        report.extend(changes);
        fs::write(status, report).unwrap();
    })
    .await
    .expect("Mermaid gallery must finish within 90 seconds");
}
