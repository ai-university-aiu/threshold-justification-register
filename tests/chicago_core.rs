// Import the shared helpers - Purpose: Run whole commands
mod common;
// Import the helpers - Purpose: Short names
use common::{run, PIPELINE, REGISTER};
// Import the real local files - Purpose: Real parts together
use threshold_justification_register::storage_adapter::LocalStorage;

// Define a function called folder with a name and files - Purpose: A fresh folder of real files
fn folder(name: &str, files: &[(&str, &[u8])]) -> String {
    // Build the path - Purpose: Inside the build folder
    let root = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    // Create it - Purpose: May already exist
    std::fs::create_dir_all(&root).unwrap();
    // Write each file - Purpose: Real bytes
    for (file, bytes) in files { std::fs::write(format!("{root}/{file}"), bytes).unwrap(); }
    // Return the folder - Purpose: Tests build paths from it
    root
}

// Define a function called check with a register and one configuration file - Purpose: Run check on real files
fn check(name: &str, register: &str, file_name: &str, content: &[u8]) -> (u8, String, String) {
    // Write both files - Purpose: Real input
    let root = folder(name, &[("register.json", register.as_bytes()), (file_name, content)]);
    // Run the command - Purpose: JSON output
    run(&LocalStorage, &["check", "--register", &format!("{root}/register.json"), "--configuration", &format!("{root}/{file_name}"), "--today", "2026-12-23", "--output_format", "json"])
}

// Mark as a test - Purpose: A clean pair
#[test]
// Define the test - Purpose: A complete register with matching files has no findings
fn test_clean_pair_passes() {
    // Run it - Purpose: Real files
    let (code, output, _) = check("clean", REGISTER, "pipeline.json", PIPELINE.as_bytes());
    // Check the answer - Purpose: Success and empty list
    assert!(code == 0 && output.contains("\"findings\": []"));
}

// Mark as a test - Purpose: Report to a file
#[test]
// Define the test - Purpose: --out writes the same bytes as standard output
fn test_out_writes_the_report() {
    // Write the register - Purpose: Input
    let root = folder("out", &[("register.json", REGISTER.as_bytes())]);
    // Build the arguments - Purpose: A history command
    let register = format!("{root}/register.json");
    // Run to standard output - Purpose: The expected bytes
    let shown = run(&LocalStorage, &["history", "--register", &register, "--metric", "accuracy"]).1;
    // Run to a file - Purpose: Same command with --out
    run(&LocalStorage, &["history", "--register", &register, "--metric", "accuracy", "--out", &format!("{root}/report.txt")]);
    // Compare - Purpose: Identical
    assert_eq!(std::fs::read_to_string(format!("{root}/report.txt")).unwrap(), shown);
    // Refuse the register written another way - Purpose: The same file through a dot segment
    assert_eq!(run(&LocalStorage, &["history", "--register", &register, "--metric", "accuracy", "--out", &format!("{root}/./register.json")]).0, 2);
}

// Mark as a test - Purpose: Schema errors
#[test]
// Define the test - Purpose: Misspellings, wrong types, repeats and impossible dates are refused with code two
fn test_register_rule_breaks_are_schema_errors() {
    // List broken registers - Purpose: One rule each
    let broken = [
        // Misspelled field - Purpose: Must not pass unnoticed
        REGISTER.replace("\"reason\"", "\"reson\""),
        // Quoted value - Purpose: A text is not a number
        REGISTER.replace("0.9,", "\"0.9\","),
        // Impossible date - Purpose: February has no thirtieth day
        REGISTER.replace("2027-06-30", "2027-02-30"),
        // Repeated key - Purpose: One value would be lost
        REGISTER.replace("\"value\":0.9", "\"value\":0.9,\"value\":0.8"),
        // Unknown comparison - Purpose: Four words only
        REGISTER.replace("\"below\"", "\"under\""),
        // Bad pointer - Purpose: Must start with a slash
        REGISTER.replace("/gates/accuracy_threshold", "gates"),
        // Wrong version - Purpose: Future versions must not be misread
        REGISTER.replace("\"schema_version\":\"1\"", "\"schema_version\":\"2\""),
        // Discovery switched off - Purpose: An empty list would find nothing
        REGISTER.replace("\"entries\"", "\"discovery_key_patterns\":[],\"entries\""),
    ];
    // Try each one - Purpose: All exit with two
    for (place, register) in broken.iter().enumerate() {
        // Run it - Purpose: Real files
        let (code, _, errors) = check(&format!("broken{place}"), register, "pipeline.json", PIPELINE.as_bytes());
        // Check the code and the machine form - Purpose: Error response
        assert!(code == 2 && errors.contains("\"error_code\": \"schema_error\""), "case {place}: {code} {errors}");
    }
}

// Mark as a test - Purpose: Repeated names
#[test]
// Define the test - Purpose: Two entries may not share a name
fn test_repeated_threshold_name_is_refused() {
    // Double the entry - Purpose: Same name twice
    let entry = &REGISTER[REGISTER.find("[{").unwrap() + 1..REGISTER.len() - 2];
    // Build the register - Purpose: Two copies
    let doubled = REGISTER.replace(entry, &format!("{entry},{entry}"));
    // Run it - Purpose: Refused
    assert_eq!(check("doubled", &doubled, "pipeline.json", PIPELINE.as_bytes()).0, 2);
}

// Mark as a test - Purpose: Discovery
#[test]
// Define the test - Purpose: Keys above and letter case are honored and words are left alone
fn test_discovery_finds_nested_and_capitalized_keys() {
    // Write a file with several shapes - Purpose: Nested, capitals, words
    let content = br#"{"gates":{"accuracy_threshold":0.9},"Thresholds":{"loss":[1,2]},"threshold_mode":"strict","THRESHOLD_on":true,"other":5}"#;
    // Run it - Purpose: Two numbers under a capitalized key
    let (code, output, _) = check("discovery", REGISTER, "pipeline.json", content);
    // Check the findings - Purpose: Exactly the two list items
    assert!(code == 1 && output.matches("unregistered_threshold").count() == 2 && output.contains("/Thresholds/loss/1"));
}

// Mark as a test - Purpose: Hostile text
#[test]
// Define the test - Purpose: Control characters never reach the terminal in text output
fn test_text_output_removes_control_characters() {
    // Put an escape sequence in the reason - Purpose: A file must not disturb a terminal
    let root = folder("control", &[("register.json", REGISTER.replace("\"reason\":\"r\"", "\"reason\":\"a\\u001b[2J\\nb\\u202e\"").as_bytes())]);
    // Show the history - Purpose: Text form
    let (code, output, _) = run(&LocalStorage, &["history", "--register", &format!("{root}/register.json"), "--metric", "accuracy"]);
    // Check the characters - Purpose: Only line feeds remain
    assert!(code == 0 && !output.chars().any(|c| (c.is_control() && c != '\n') || c == '\u{202e}'));
}

// Mark as a test - Purpose: Argument mistakes
#[test]
// Define the test - Purpose: Mistakes exit with two and help exits with zero
fn test_argument_errors_and_help() {
    // Check a missing option - Purpose: --today is required
    assert_eq!(run(&LocalStorage, &["check", "--register", "x.json"]).0, 2);
    // Check the two exclusive options - Purpose: register_only with configuration
    assert_eq!(run(&LocalStorage, &["check", "--register", "x.json", "--today", "2026-12-23", "--register_only", "--configuration", "y.json"]).0, 2);
    // Check help - Purpose: Not an error
    assert_eq!(run(&LocalStorage, &["--help"]).0, 0);
}

// Apply only without the cloud feature - Purpose: The default build has no cloud part
#[cfg(not(feature = "cloud_storage"))]
// Mark as a test - Purpose: Honest refusal
#[test]
// Define the test - Purpose: A cloud address exits with two and names the feature
fn test_cloud_address_without_the_feature_names_it() {
    // Run against a cloud address - Purpose: No network is used
    let (code, _, errors) = run(&LocalStorage, &["history", "--register", "s3://bucket/register.json", "--metric", "accuracy"]);
    // Check the answer - Purpose: Configuration error
    assert!(code == 2 && errors.contains("cloud_storage"));
}
