use std::collections::BTreeMap;

use super::run_tool;

#[tokio::test]
async fn non_json_tool_output_returns_an_mcp_error() {
    let result = run_tool(|| Ok(BTreeMap::from([(vec![1], 2)]))).await;
    assert_eq!(result.is_error, Some(true));
    assert_eq!(
        result.content[0].as_text().unwrap().text,
        "key must be a string"
    );
}

#[tokio::test]
async fn worker_panic_returns_an_mcp_error() {
    let result = run_tool::<()>(|| panic!("test worker failure")).await;
    assert_eq!(result.is_error, Some(true));
    assert!(
        result.content[0]
            .as_text()
            .unwrap()
            .text
            .starts_with("Tool execution failed:")
    );
}
