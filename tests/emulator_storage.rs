// Build these tests only with the cloud feature - Purpose: The default build has no cloud code
#![cfg(feature = "cloud_storage")]
// Import the shared helpers - Purpose: The example documents
mod common;
// Import the documents - Purpose: A clean pair
use common::{PIPELINE, REGISTER};
// Import the writer trait - Purpose: Feed standard input
use std::io::Write;
// Import the process types - Purpose: Run the helper and the real program
use std::process::{Command, Stdio};

// Set the dummy settings - Purpose: Point the real program at local emulators only
const ENVIRONMENT: [(&str, &str); 8] = [("AWS_ENDPOINT", "http://127.0.0.1:5001"), ("AWS_ALLOW_HTTP", "true"), ("AWS_REGION", "us-east-1"), ("AWS_ACCESS_KEY_ID", "test"), ("AWS_SECRET_ACCESS_KEY", "test"), ("AWS_EC2_METADATA_DISABLED", "true"), ("STORAGE_EMULATOR_HOST", "127.0.0.1:4443"), ("AZURE_STORAGE_USE_EMULATOR", "true")];

// Define a function called enabled - Purpose: A plain cargo test never uses the network
fn enabled() -> bool {
    // Read the switch - Purpose: Only the value 1 turns the tests on
    let on = std::env::var("EMULATOR_TESTS").is_ok_and(|value| value == "1");
    // Say when skipping - Purpose: A silent pass would hide that nothing ran
    if !on { println!("SKIPPED: set EMULATOR_TESTS=1 to run against local emulators"); }
    // Return the switch - Purpose: The test returns early when off
    on
}

// Define a function called helper with arguments and input - Purpose: Prepare the emulators
fn helper(arguments: &[&str], input: &[u8]) -> (bool, Vec<u8>) {
    // Start the helper - Purpose: Isolated Python
    let mut child = Command::new("python3").arg("-I").arg("tests/emulator_setup.py").args(arguments).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    // Send the input - Purpose: Then close it
    child.stdin.take().unwrap().write_all(input).unwrap();
    // Wait - Purpose: Collect the answer
    let output = child.wait_with_output().unwrap();
    // Return success and bytes - Purpose: Tests check both
    (output.status.success(), output.stdout)
}

// Define a function called program with arguments and settings - Purpose: Run the real binary
fn program(arguments: &[&str], settings: &[(&str, &str)]) -> (Option<i32>, String) {
    // Run it - Purpose: Real environment handling
    let output = Command::new(env!("CARGO_BIN_EXE_threshold_justification_register")).args(arguments).envs(settings.iter().copied()).output().unwrap();
    // Return code and both streams - Purpose: Messages help on failure
    (output.status.code(), format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr)))
}

// Define a function called round_trip with a platform, root and bucket - Purpose: Read inputs from the emulator and optionally write the report there
fn round_trip(platform: &str, root: &str, bucket: &str, writes: bool) {
    // Create the bucket - Purpose: Unique to this tool
    assert!(helper(&[platform, "create", bucket], b"").0, "{platform} did not answer");
    // Seed both files - Purpose: Through the emulator's own interface
    assert!(helper(&[platform, "put", bucket, "register.json"], REGISTER.as_bytes()).0 && helper(&[platform, "put", bucket, "pipeline.json"], PIPELINE.as_bytes()).0);
    // Name the files - Purpose: Cloud addresses
    let (register, pipeline, report) = (format!("{root}/register.json"), format!("{root}/pipeline.json"), format!("{root}/report.txt"));
    // Build the command - Purpose: A check
    let mut arguments = vec!["check", "--register", &register, "--configuration", &pipeline, "--today", "2026-12-23"];
    // Run to standard output - Purpose: Prove reading
    let (code, shown) = program(&arguments, &ENVIRONMENT);
    // Check the verdict - Purpose: Clean
    assert_eq!(code, Some(0), "{shown}");
    // Write the report when the emulator allows it - Purpose: Prove writing
    if writes {
        // Add the target - Purpose: Same bucket
        arguments.extend(["--out", &report]);
        // Run again - Purpose: Write
        let (code, said) = program(&arguments, &ENVIRONMENT);
        // Check success - Purpose: Written
        assert_eq!(code, Some(0), "{said}");
        // Read it back another way - Purpose: Two separate paths
        assert_eq!(helper(&[platform, "get", bucket, "report.txt"], b"").1, shown.as_bytes());
    }
    // Remove the objects and the bucket - Purpose: Leave the shared emulator clean
    for name in ["register.json", "pipeline.json", "report.txt", ""] { helper(&[platform, "delete", bucket, name], b""); }
}

// Set the bucket prefix - Purpose: Unique to this tool
const BUCKET: &str = "threshold-justification-register";

// Mark as a test - Purpose: Amazon form
#[test]
// Define the test - Purpose: Read and write against moto
fn test_amazon_emulator() {
    // Skip unless asked - Purpose: Hermetic by default
    if !enabled() { return; }
    // Name the bucket - Purpose: Unique per run
    let bucket = format!("{BUCKET}-s3-{}", std::process::id());
    // Run the round trip - Purpose: Both directions
    round_trip("s3", &format!("s3://{bucket}"), &bucket, true);
}

// Mark as a test - Purpose: Azure form
#[test]
// Define the test - Purpose: Read and write against Azurite
fn test_azure_emulator() {
    // Skip unless asked - Purpose: Hermetic by default
    if !enabled() { return; }
    // Name the container - Purpose: Unique per run
    let bucket = format!("{BUCKET}-az-{}", std::process::id());
    // Run the round trip - Purpose: Both directions
    round_trip("azure", &format!("abfss://{bucket}"), &bucket, true);
}

// Mark as a test - Purpose: Google form
#[test]
// Define the test - Purpose: Read against fake-gcs-server, which refuses the upload the client sends
fn test_google_emulator_read() {
    // Skip unless asked - Purpose: Hermetic by default
    if !enabled() { return; }
    // Name the bucket - Purpose: Unique per run
    let bucket = format!("{BUCKET}-gs-{}", std::process::id());
    // Run the reading half - Purpose: Writing is tested on the testbench
    round_trip("gs", &format!("gs://{bucket}"), &bucket, false);
}

// Mark as a test - Purpose: Google write
#[test]
// Define the test - Purpose: The bytes arrive at storage-testbench although the client reports a missing header
fn test_google_testbench_write() {
    // Skip unless asked - Purpose: Hermetic by default
    if !enabled() { return; }
    // Name the bucket - Purpose: Unique per run
    let bucket = format!("{BUCKET}-tb-{}", std::process::id());
    // Create it - Purpose: On the testbench
    assert!(helper(&["testbench", "create", &bucket], b"").0, "storage-testbench did not answer");
    // Write a local register - Purpose: Input stays local
    let register = format!("{}/testbench_register.json", env!("CARGO_TARGET_TMPDIR"));
    // Save it - Purpose: Real file
    std::fs::write(&register, REGISTER).unwrap();
    // Point Google at the testbench - Purpose: Override the fake-gcs-server address
    let mut settings = ENVIRONMENT.to_vec();
    // Set the host - Purpose: Port nine thousand
    settings.push(("STORAGE_EMULATOR_HOST", "127.0.0.1:9000"));
    // Write a history report there - Purpose: Exercise the write path
    let (code, said) = program(&["history", "--register", &register, "--metric", "accuracy", "--out", &format!("gs://{bucket}/report.txt")], &settings);
    // Read the bytes back through the JSON interface - Purpose: Prove arrival
    let (found, bytes) = helper(&["testbench", "get", &bucket, "report.txt"], b"");
    // Print the client result - Purpose: The completion document records it
    println!("testbench write exit code {code:?}: {said}");
    // Check the bytes - Purpose: They arrived
    assert!(found && bytes.starts_with(b"accuracy_gate: accuracy below 0.9"));
    // Clean up - Purpose: Leave the emulator clean
    for name in ["report.txt", ""] { helper(&["testbench", "delete", &bucket, name], b""); }
}
