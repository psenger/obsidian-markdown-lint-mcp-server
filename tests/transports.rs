use std::{process::Stdio, time::Duration};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
    response::Response,
};
use obsidian_markdown_lint_mcp_server::server::http_router;
use rmcp::transport::streamable_http_server::StreamableHttpServerConfig;
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
    time::timeout,
};
use tower::ServiceExt;

const PROTOCOL: &str = "2025-06-18";
const TIMEOUT: Duration = Duration::from_secs(10);
const BINARY: &str = env!("CARGO_BIN_EXE_obsidian-markdown-lint-mcp-server");
const SERVER_NAME: &str = "obsidian-markdown-lint-mcp-server";
const LINT_INPUT: &str = "# Heading\n\n### Skipped level\n";
const FLOWCHART_SOURCE: &str =
    "flowchart LR\n    A[Start] --> B[Run linter]\n    B --> C[Review result]\n";

fn initialize() -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": PROTOCOL,
            "capabilities": {},
            "clientInfo": {"name": "rust-transport-test", "version": "1"}
        }
    })
}

fn initialized() -> Value {
    json!({"jsonrpc":"2.0","method":"notifications/initialized"})
}

fn list_tools() -> Value {
    json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})
}

fn call_tool(id: u8, name: &str, arguments: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":arguments}})
}

fn assert_initialize(response: &Value) {
    assert_eq!(response["result"]["protocolVersion"], PROTOCOL);
    assert_eq!(response["result"]["serverInfo"]["name"], SERVER_NAME);
    assert!(response["result"]["capabilities"]["tools"].is_object());
}

fn assert_tool_list(response: &Value) {
    let tools = response["result"]["tools"].as_array().unwrap();
    let mut names: Vec<_> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "extract_mermaid_from_svg",
            "lint_markdown",
            "render_mermaid_diagrams",
            "validate_front_matter"
        ]
    );
    for tool in tools {
        assert_eq!(tool["inputSchema"]["type"], "object");
        assert!(tool["title"].is_string());
    }
}

fn tool_payload(response: &Value) -> Value {
    let result = &response["result"];
    assert_ne!(result["isError"], true, "{response}");
    let blocks = result["content"].as_array().expect("MCP text result");
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0]["type"], "text");
    serde_json::from_str(blocks[0]["text"].as_str().unwrap()).unwrap()
}

#[tokio::test]
async fn stdio_discovers_and_calls_all_four_tools_then_exits_on_eof() {
    timeout(TIMEOUT, async {
        let mut child = Command::new(BINARY)
            .kill_on_drop(true)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap()).lines();

        let requests = [
            initialize(),
            initialized(),
            list_tools(),
            call_tool(3, "lint_markdown", json!({"content":LINT_INPUT})),
            call_tool(
                4,
                "validate_front_matter",
                json!({"content":"---\ntitle: A\n---\n","schema":{"required":["title"]}}),
            ),
            call_tool(
                5,
                "render_mermaid_diagrams",
                json!({
                    "content":format!("```mermaid\n{FLOWCHART_SOURCE}```\n"),
                    "attachments_dir":"attachments","document_title":"Test"
                }),
            ),
        ];
        for request in requests {
            stdin
                .write_all(format!("{request}\n").as_bytes())
                .await
                .unwrap();
            if let Some(id) = request["id"].as_u64() {
                let line = stdout.next_line().await.unwrap().expect("MCP response");
                let response: Value =
                    serde_json::from_str(&line).expect("stdout contains JSON-RPC");
                assert_eq!(response["id"], id);
                match id {
                    1 => assert_initialize(&response),
                    2 => assert_tool_list(&response),
                    3 => assert_eq!(
                        tool_payload(&response)["errors"][0]["rule"],
                        "MD001/heading-increment"
                    ),
                    4 => assert_eq!(tool_payload(&response)["valid"], true),
                    5 => {
                        use base64::{Engine, engine::general_purpose::STANDARD};
                        let payload = tool_payload(&response);
                        assert_eq!(
                            payload["svgs"][0]["path"],
                            "attachments/test/flowchart-1.svg"
                        );
                        let svg = String::from_utf8(
                            STANDARD
                                .decode(payload["svgs"][0]["data"].as_str().unwrap())
                                .unwrap(),
                        )
                        .unwrap();
                        let document = roxmltree::Document::parse(&svg).unwrap();
                        for label in ["Start", "Run linter", "Review result"] {
                            assert!(
                                document.descendants().any(|node| {
                                    node.has_tag_name("text")
                                        && node
                                            .descendants()
                                            .filter(roxmltree::Node::is_text)
                                            .filter_map(|child| child.text())
                                            .collect::<String>()
                                            == label
                                }),
                                "missing native SVG text for {label}"
                            );
                        }
                        assert_eq!(payload["svgs"][0]["byte_length"], svg.len());
                        let call =
                            call_tool(6, "extract_mermaid_from_svg", json!({"svg_content":svg}));
                        stdin
                            .write_all(format!("{call}\n").as_bytes())
                            .await
                            .unwrap();
                        let line = stdout.next_line().await.unwrap().expect("extract response");
                        let response: Value = serde_json::from_str(&line).unwrap();
                        assert_eq!(response["id"], 6);
                        assert_eq!(tool_payload(&response)["source"], FLOWCHART_SOURCE);
                    }
                    _ => unreachable!(),
                }
            }
        }
        drop(stdin);
        assert!(child.wait().await.unwrap().success());
        assert!(stdout.next_line().await.unwrap().is_none());
    })
    .await
    .expect("stdio session finished");
}

#[tokio::test]
async fn stdio_exits_cleanly_when_stdin_is_already_closed() {
    let mut child = Command::new(BINARY)
        .kill_on_drop(true)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    assert!(
        timeout(TIMEOUT, child.wait())
            .await
            .unwrap()
            .unwrap()
            .success()
    );
}

#[tokio::test]
async fn executable_reports_help_version_and_invalid_configuration() {
    timeout(TIMEOUT, async {
        for (argument, expected) in [
            ("--help", "[--http]"),
            ("--version", env!("CARGO_PKG_VERSION")),
        ] {
            let result = Command::new(BINARY).arg(argument).output().await.unwrap();
            assert!(result.status.success());
            let output = String::from_utf8(result.stdout).unwrap();
            assert!(output.contains(SERVER_NAME) && output.contains(expected));
        }

        let result = Command::new(BINARY)
            .arg("--unknown")
            .output()
            .await
            .unwrap();
        assert!(!result.status.success());
        assert!(
            String::from_utf8(result.stderr)
                .unwrap()
                .contains("Unknown arguments")
        );

        let result = Command::new(BINARY)
            .arg("--http")
            .env_remove("MCP_BIND_ADDRESS")
            .env("PORT", "invalid")
            .output()
            .await
            .unwrap();
        assert!(!result.status.success());
        assert!(
            String::from_utf8(result.stderr)
                .unwrap()
                .contains("InvalidDigit")
        );
    })
    .await
    .expect("executable reports argument and configuration results");
}

#[cfg(unix)]
#[tokio::test]
async fn http_executable_serves_loopback_and_shuts_down_on_sigterm() {
    timeout(TIMEOUT, async {
        let mut child = Command::new(BINARY)
            .arg("--http")
            .env_remove("MCP_BIND_ADDRESS")
            .env("PORT", "0")
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut stderr = BufReader::new(child.stderr.take().unwrap()).lines();
        let ready = stderr.next_line().await.unwrap().expect("HTTP listen address");
        let address = ready
            .strip_prefix(&format!("{SERVER_NAME} listening at http://"))
            .and_then(|rest| rest.strip_suffix("/mcp"))
            .unwrap_or_else(|| panic!("Unexpected HTTP startup: {ready}"));
        assert!(address.starts_with("127.0.0.1:"));

        let mut connection = tokio::net::TcpStream::connect(address).await.unwrap();
        let body = initialize().to_string();
        let request = format!(
            "POST /mcp HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        connection.write_all(request.as_bytes()).await.unwrap();
        let mut response = String::new();
        connection.read_to_string(&mut response).await.unwrap();
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");
        let event = response.lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .find(|data| !data.trim().is_empty())
            .expect("JSON-RPC SSE event");
        assert_initialize(&serde_json::from_str(event).unwrap());

        let signal = Command::new("kill")
            .args(["-TERM", &child.id().unwrap().to_string()])
            .status()
            .await
            .unwrap();
        assert!(signal.success());
        assert!(child.wait().await.unwrap().success());
    })
    .await
    .expect("HTTP executable initializes and exits cleanly after SIGTERM");
}

async fn http(
    app: &Router,
    method: Method,
    path: &str,
    session: Option<&str>,
    body: Body,
) -> Response {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("host", "localhost")
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream");
    if let Some(session) = session {
        request = request
            .header("mcp-session-id", session)
            .header("mcp-protocol-version", PROTOCOL);
    }
    app.clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap()
}

async fn rpc_http(app: &Router, session: Option<&str>, message: Value) -> Response {
    http(
        app,
        Method::POST,
        "/mcp",
        session,
        Body::from(message.to_string()),
    )
    .await
}

async fn sse_payload(response: Response) -> Value {
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "text/event-stream");
    let body = timeout(TIMEOUT, to_bytes(response.into_body(), 1024 * 1024))
        .await
        .unwrap()
        .unwrap();
    let event = std::str::from_utf8(&body)
        .unwrap()
        .lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .find(|data| !data.trim().is_empty())
        .expect("JSON-RPC SSE event");
    serde_json::from_str(event.trim()).unwrap()
}

#[tokio::test]
async fn http_initializes_routes_two_sessions_and_terminates_them() {
    timeout(TIMEOUT, async {
        let config = StreamableHttpServerConfig::default();
        let cancellation = config.cancellation_token.clone();
        let app = http_router(config);
        let mut sessions = Vec::new();
        for _ in 0..2 {
            let response = rpc_http(&app, None, initialize()).await;
            let session = response.headers()["mcp-session-id"]
                .to_str()
                .unwrap()
                .to_owned();
            assert_initialize(&sse_payload(response).await);
            assert_eq!(
                rpc_http(&app, Some(&session), initialized()).await.status(),
                StatusCode::ACCEPTED
            );
            sessions.push(session);
        }
        let [first, second] = sessions.as_slice() else {
            unreachable!()
        };
        assert_ne!(first, second);
        assert_tool_list(&sse_payload(rpc_http(&app, Some(first), list_tools()).await).await);
        let result = rpc_http(
            &app,
            Some(second),
            call_tool(3, "lint_markdown", json!({"content":LINT_INPUT})),
        )
        .await;
        assert_eq!(
            tool_payload(&sse_payload(result).await)["errors"][0]["rule"],
            "MD001/heading-increment"
        );

        let stream = http(&app, Method::GET, "/mcp", Some(second), Body::empty()).await;
        assert_eq!(stream.status(), StatusCode::OK);
        assert_eq!(stream.headers()["content-type"], "text/event-stream");

        let deleted = http(&app, Method::DELETE, "/mcp", Some(first), Body::empty()).await;
        assert!(deleted.status().is_success());
        assert_eq!(
            rpc_http(&app, Some(first), list_tools()).await.status(),
            StatusCode::NOT_FOUND
        );

        cancellation.cancel();
        let _ = to_bytes(stream.into_body(), 1024 * 1024).await.unwrap();
    })
    .await
    .expect("HTTP sessions finished");
}

#[tokio::test]
async fn http_rejects_missing_sessions_empty_bodies_and_wrong_routes() {
    let app = http_router(StreamableHttpServerConfig::default());
    assert_eq!(
        rpc_http(&app, None, list_tools()).await.status(),
        StatusCode::BAD_REQUEST
    );
    for (method, path, expected) in [
        (Method::POST, "/mcp", StatusCode::BAD_REQUEST),
        (Method::GET, "/mcp", StatusCode::BAD_REQUEST),
        (Method::PUT, "/mcp", StatusCode::METHOD_NOT_ALLOWED),
        (Method::POST, "/nope", StatusCode::NOT_FOUND),
    ] {
        assert_eq!(
            http(&app, method, path, None, Body::empty()).await.status(),
            expected
        );
    }
}

#[tokio::test]
async fn http_rejects_foreign_host_or_browser_origin() {
    let app = http_router(StreamableHttpServerConfig::default());
    for (host, origin) in [
        ("example.com", "http://localhost"),
        ("localhost", "https://example.com"),
    ] {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/mcp")
            .header("host", host)
            .header("origin", origin)
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream")
            .body(Body::from(initialize().to_string()))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(request).await.unwrap().status(),
            StatusCode::FORBIDDEN
        );
    }
}

#[tokio::test]
async fn http_reports_a_render_error_without_ending_the_session() {
    let app = http_router(StreamableHttpServerConfig::default());
    let response = rpc_http(&app, None, initialize()).await;
    let session = response.headers()["mcp-session-id"]
        .to_str()
        .unwrap()
        .to_owned();
    assert_initialize(&sse_payload(response).await);
    assert_eq!(
        rpc_http(&app, Some(&session), initialized()).await.status(),
        StatusCode::ACCEPTED
    );
    let request = call_tool(
        3,
        "render_mermaid_diagrams",
        json!({
            "content": format!("{fence}mermaid\n{FLOWCHART_SOURCE}{fence}\n", fence = "```"),
            "attachments_dir": "attachments", "document_title": "Test", "background": "not a color",
        }),
    );
    let response = sse_payload(rpc_http(&app, Some(&session), request).await).await;
    assert_eq!(response["result"]["isError"], true);
    assert_eq!(
        response["result"]["content"][0]["text"],
        "Expected a CSS background color"
    );
    assert_tool_list(&sse_payload(rpc_http(&app, Some(&session), list_tools()).await).await);
}
