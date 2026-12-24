// Mark as a test - Purpose: Run under the test harness
#[test]
// Define the test - Purpose: Every case reproduces its output byte for byte and its exit code, twice
fn test_conformance_suite_replays_byte_for_byte() {
    // List the case folders in sorted order - Purpose: Deterministic replay
    let mut cases: Vec<_> = std::fs::read_dir("conformance/cases").unwrap().map(|entry| entry.unwrap().path()).collect();
    // Sort them - Purpose: Stable order
    cases.sort();
    // Check the suite size - Purpose: An empty suite proves nothing
    assert!(cases.len() >= 20);
    // Replay each case - Purpose: The real program
    for case in &cases {
        // Read the arguments - Purpose: One per line
        let arguments = std::fs::read_to_string(case.join("arguments.txt")).unwrap();
        // Read the expected bytes - Purpose: The recorded answer
        let expected = std::fs::read_to_string(case.join("expected_output.txt")).unwrap();
        // Read the expected code - Purpose: The recorded status
        let code: i32 = std::fs::read_to_string(case.join("expected_exit_code.txt")).unwrap().trim().parse().unwrap();
        // Run twice - Purpose: Identical across runs
        for _ in 0..2 {
            // Run the program in the inputs folder - Purpose: Recorded paths are relative to it
            let found = std::process::Command::new(env!("CARGO_BIN_EXE_threshold_justification_register")).args(arguments.lines()).current_dir("conformance/inputs").output().unwrap();
            // Compare bytes and code - Purpose: Byte exact
            assert_eq!((String::from_utf8(found.stdout).unwrap(), found.status.code()), (expected.clone(), Some(code)), "case {}", case.display());
        }
    }
}
