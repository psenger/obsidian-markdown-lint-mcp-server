use super::embed_source;

#[test]
fn embedding_rejects_malformed_and_empty_renderer_output() {
    let malformed = embed_source("<svg><path></svg>", "graph LR\n", "#FFFFFF", 255);
    assert!(malformed.unwrap_err().starts_with("Invalid rendered SVG:"));

    let empty = embed_source("<svg/>", "graph LR\n", "#FFFFFF", 255);
    assert_eq!(empty.unwrap_err(), "The renderer produced an empty SVG");
}
