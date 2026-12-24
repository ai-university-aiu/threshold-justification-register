// Import the shared helpers - Purpose: Run whole commands
mod common;
// Import the helpers - Purpose: Short names
use common::{memory, run};
// Import the limits - Purpose: Build inputs just past them
use threshold_justification_register::strict_document_reading::{DOCUMENT_BYTE_LIMIT, DOCUMENT_DEPTH_LIMIT, DOCUMENT_NODE_LIMIT};

// Define a function called code with a file name and content - Purpose: Use the content as the register
fn code(name: &str, content: &str) -> u8 {
    // Run history - Purpose: The smallest command that reads a register
    run(&memory(&[(name, content)]), &["history", "--register", name, "--metric", "m"]).0
}

// Mark as a test - Purpose: Depth
#[test]
// Define the test - Purpose: Deep nesting is refused in both formats
fn test_deep_nesting_is_refused() {
    // Build the brackets - Purpose: Far past the limit
    let deep = "[".repeat(100_000);
    // Check both formats - Purpose: Unreadable input, no crash
    assert_eq!((code("a.json", &deep), code("a.yaml", &deep)), (3, 3));
}

// Mark as a test - Purpose: Alias bombs
#[test]
// Define the test - Purpose: Self expanding input is stopped by the node limit
fn test_alias_bomb_is_refused() {
    // Start the bomb - Purpose: Ten items
    let mut bomb = "a0: &a0 [1,1,1,1,1,1,1,1,1,1]\n".to_string();
    // Multiply it - Purpose: Each level is ten times bigger
    for level in 1..10 { bomb.push_str(&format!("a{level}: &a{level} [{}]\n", vec![format!("*a{}", level - 1); 10].join(","))); }
    // Check the refusal - Purpose: Unreadable input
    assert_eq!(code("a.yaml", &bomb), 3);
}

// Mark as a test - Purpose: Depth through aliases
#[test]
// Define the test - Purpose: Chained aliases cannot build a tree deeper than the limit
fn test_chained_aliases_cannot_exceed_the_depth_limit() {
    // Start with a nested value - Purpose: Half the limit
    let half = DOCUMENT_DEPTH_LIMIT / 2 + 1;
    // Wrap the alias once more - Purpose: Together past the limit
    let text = format!("a: &a {}1{}\nb: {}*a{}\n", "[".repeat(half), "]".repeat(half), "[".repeat(half), "]".repeat(half));
    // Check the refusal - Purpose: Unreadable input
    assert_eq!(code("a.yaml", &text), 3);
}

// Mark as a test - Purpose: Size and count
#[test]
// Define the test - Purpose: Huge files and huge counts are refused
fn test_size_and_node_limits() {
    // Check the byte limit - Purpose: One byte over
    assert_eq!(code("a.yaml", &" ".repeat(DOCUMENT_BYTE_LIMIT + 1)), 3);
    // Check the node limit - Purpose: Too many values
    assert_eq!(code("a.json", &format!("[{}1]", "1,".repeat(DOCUMENT_NODE_LIMIT))), 3);
}

// Mark as a test - Purpose: Malformed input
#[test]
// Define the test - Purpose: Broken and odd documents never succeed
fn test_malformed_documents() {
    // Check syntax errors - Purpose: Trailing text, comments, bare words
    for text in ["{} x", "{\"a\":1,}", "{'a':1}", "{\"a\":01}", "{\"a\":NaN}", "\"abc", "{\"a\":1 // c\n}", ""] { assert_eq!(code("a.json", text), 3, "{text}"); }
    // Check a self reference - Purpose: A value cannot contain itself
    assert_eq!(code("a.yaml", "a: &a [*a]\n"), 3);
    // Check repeated keys - Purpose: Schema error in both formats
    assert_eq!((code("a.yaml", "a: 1\na: 2\n"), code("a.json", "{\"a\":1,\"\\u0061\":2}")), (2, 2));
    // Check several documents - Purpose: The register is one document
    assert_eq!(code("a.yaml", "a: 1\n---\nb: 2\n"), 2);
    // Check enormous numbers - Purpose: Refused without expanding them
    assert_eq!(code("a.yaml", "schema_version: \"1\"\nentries: [{threshold_name: t, metric_name: m, comparison: above, level: watch, value: 1e999999999}]\n"), 2);
}

// Mark as a test - Purpose: An empty register
#[test]
// Define the test - Purpose: An empty register passes and says it holds zero entries
fn test_empty_register_passes_and_says_zero() {
    // Run the check - Purpose: Nothing to compare
    let (code, output, _) = run(&memory(&[("r.yaml", "schema_version: \"1\"\nentries: []\n")]), &["check", "--register", "r.yaml", "--today", "2026-12-23"]);
    // Check the statement - Purpose: Zero is visible
    assert!(code == 0 && output.starts_with("checked 0 entries"));
}
