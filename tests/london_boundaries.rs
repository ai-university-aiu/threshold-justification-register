// Import the shared helpers - Purpose: Run commands against fakes
mod common;
// Import the helpers - Purpose: Short names
use common::{memory, run, PIPELINE, REGISTER};
// Import the set - Purpose: Covered places
use std::collections::BTreeSet;
// Import the pieces under test - Purpose: One part at a time
use threshold_justification_register::check_evaluation::{check_evaluation_binding, ConfigurationFile, Finding};
// Import the register types - Purpose: Hand made entries
use threshold_justification_register::register_document::register_document_from_node;
// Import the parser - Purpose: Hand made documents
use threshold_justification_register::strict_document_reading::{strict_document_reading_parse_yaml, Document, Node};

// Define a function called tree with a text - Purpose: Make a document by hand
fn tree(text: &str) -> std::rc::Rc<Node> {
    // Parse one document - Purpose: Tests use single documents
    let Document::Single(root) = strict_document_reading_parse_yaml(text).unwrap() else { panic!("one document expected") };
    // Return it - Purpose: Hand it over
    root
}

// Mark as a test - Purpose: Exit code for success, finding, schema and location errors
#[test]
// Define the test - Purpose: The command line maps results to codes
fn test_command_line_maps_results_to_exit_codes() {
    // Build the fake files - Purpose: Clean, broken and lowered
    let storage = memory(&[("register.json", REGISTER), ("pipeline.json", PIPELINE), ("bad.json", "{}"), ("low/pipeline.json", r#"{"gates":{"accuracy_threshold":0.85}}"#)]);
    // Run each case - Purpose: One per outcome
    let code = |register: &str, file: &str| run(&storage, &["check", "--register", register, "--configuration", file, "--today", "2026-12-23"]).0;
    // Check all four - Purpose: The published contract
    assert_eq!((code("register.json", "pipeline.json"), code("register.json", "low/pipeline.json"), code("bad.json", "pipeline.json"), code("absent.json", "pipeline.json")), (0, 1, 2, 3));
}

// Mark as a test - Purpose: The conversation with storage
#[test]
// Define the test - Purpose: Files are read once each and nothing is written
fn test_check_reads_each_file_once_and_writes_nothing() {
    // Build the fake files - Purpose: A clean pair
    let storage = memory(&[("register.json", REGISTER), ("pipeline.json", PIPELINE)]);
    // Run the check - Purpose: Record the calls
    run(&storage, &["check", "--register", "register.json", "--configuration", "pipeline.json", "--today", "2026-12-23"]);
    // Compare the calls - Purpose: No writes
    assert_eq!(*storage.calls.borrow(), vec!["read register.json", "read pipeline.json"]);
}

// Mark as a test - Purpose: Failing output
#[test]
// Define the test - Purpose: A writer that fails gives exit code three
fn test_failing_output_stream_gives_code_three() {
    // Define a writer that always fails - Purpose: Stand in for a closed pipe
    struct Closed;
    // Implement writing - Purpose: Always refuse
    impl std::io::Write for Closed {
        // Refuse writes - Purpose: Closed pipe
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> { Err(std::io::ErrorKind::BrokenPipe.into()) }
        // Accept flush - Purpose: Required by the trait
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }
    // Build the arguments - Purpose: A history command
    let arguments: Vec<String> = ["x", "history", "--register", "register.json", "--metric", "accuracy"].iter().map(|text| text.to_string()).collect();
    // Run with the closed stream - Purpose: The error is reported
    let code = threshold_justification_register::command_line::command_line_run(&arguments, &memory(&[("register.json", REGISTER)]), &mut Closed, &mut Vec::new());
    // Check the code - Purpose: Location error
    assert_eq!(code, 3);
}

// Mark as a test - Purpose: Binding rules alone
#[test]
// Define the test - Purpose: Each binding outcome adds the right finding
fn test_binding_outcomes_with_hand_made_documents() {
    // Make the entry - Purpose: From the clean register
    let entry = register_document_from_node(&tree(REGISTER)).unwrap().entries.remove(0);
    // Define one trial - Purpose: A file content to the finding kinds
    let trial = |content: &str| {
        // Make the file list - Purpose: One hand made file
        let files = [ConfigurationFile { location: "deploy/pipeline.json".to_string(), root: Some(tree(content)) }];
        // Collect findings - Purpose: Recorded list
        let mut findings: Vec<Finding> = Vec::new();
        // Run the rule - Purpose: The part under test
        check_evaluation_binding(&entry, &entry.bindings[0], &files, &mut BTreeSet::new(), &mut findings).unwrap();
        // Return the kinds - Purpose: Compare them
        findings.iter().map(|finding| finding.finding_kind).collect::<Vec<_>>()
    };
    // Check agreement - Purpose: Same number, agreeing operator
    assert!(trial(r#"{"gates":{"accuracy_threshold":"accuracy < 9e-1"}}"#).is_empty());
    // Check both mismatches - Purpose: Number and operator
    assert_eq!(trial(r#"{"gates":{"accuracy_threshold":">= 0.8"}}"#), vec!["value_mismatch", "comparison_mismatch"]);
    // Check percent - Purpose: 90 is not 0.9
    assert_eq!(trial(r#"{"gates":{"accuracy_threshold":90}}"#), vec!["value_mismatch"]);
    // Check unsupported - Purpose: Joined conditions
    assert_eq!(trial(r#"{"gates":{"accuracy_threshold":"a > 1 and a < 2"}}"#), vec!["unsupported_binding_value"]);
    // Check missing - Purpose: No such place
    assert_eq!(trial(r#"{"gates":{}}"#), vec!["binding_missing"]);
}

// Mark as a test - Purpose: Ambiguity
#[test]
// Define the test - Purpose: Two files matching one binding is a configuration error
fn test_ambiguous_binding_file_name_is_refused() {
    // Build two files of one name - Purpose: Both end in pipeline.json
    let storage = memory(&[("register.json", REGISTER), ("a/pipeline.json", PIPELINE), ("b/pipeline.json", PIPELINE)]);
    // Run the check - Purpose: Never guess
    let (code, _, errors) = run(&storage, &["check", "--register", "register.json", "--configuration", "a/pipeline.json", "b/pipeline.json", "--today", "2026-12-23"]);
    // Check the refusal - Purpose: Code two
    assert!(code == 2 && errors.contains("more than one"));
}

// Mark as a test - Purpose: Four address forms
#[test]
// Define the test - Purpose: The same content gives the same verdict from every location form
fn test_four_location_forms_give_the_same_verdict() {
    // Run each form - Purpose: A fake stands in for the platforms
    let verdicts: Vec<_> = ["dir", "gs://bucket", "s3://bucket", "abfss://box@name.dfs.core.windows.net"].iter().map(|root| {
        // Name the two files - Purpose: Under the root
        let (register, pipeline) = (format!("{root}/register.json"), format!("{root}/pipeline.json"));
        // Run the check - Purpose: With an overdue date
        run(&memory(&[(&register, REGISTER), (&pipeline, r#"{"gates":{"accuracy_threshold":0.9}}"#)]), &["check", "--register", &register, "--configuration", &pipeline, "--today", "2028-01-01"])
    // Gather the results - Purpose: One per form
    }).collect();
    // Compare all four - Purpose: Identical
    assert!(verdicts.windows(2).all(|pair| pair[0] == pair[1]) && verdicts[0].0 == 1);
}

// Mark as a test - Purpose: The input files stay untouched
#[test]
// Define the test - Purpose: --out may not name a file that the command reads
fn test_out_may_not_overwrite_an_input() {
    // Build the files - Purpose: A clean pair
    let storage = memory(&[("register.json", REGISTER), ("pipeline.json", PIPELINE)]);
    // Try the register and the configuration - Purpose: Both are inputs
    for target in ["register.json", "pipeline.json"] {
        // Run with --out on an input - Purpose: Must be refused
        let (code, _, _) = run(&storage, &["check", "--register", "register.json", "--configuration", "pipeline.json", "--today", "2026-12-23", "--out", target]);
        // Check the refusal - Purpose: Configuration error
        assert_eq!(code, 2);
    }
    // Check nothing was written - Purpose: Only reads or nothing
    assert!(storage.calls.borrow().iter().all(|call| !call.starts_with("write")));
}
