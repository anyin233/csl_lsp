#[test]
fn readme_mentions_semantic_tokens_and_completion() {
    let readme = std::fs::read_to_string("README.md").expect("README.md must exist");
    assert!(readme.contains("completion"));
    assert!(readme.contains("semantic tokens"));
}
