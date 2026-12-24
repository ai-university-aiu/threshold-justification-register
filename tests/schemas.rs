// Import the shared helpers - Purpose: Run whole commands
mod common;
// Import the helpers - Purpose: Short names
use common::{memory, run, REGISTER};

// Define a function called valid with a schema name and a document - Purpose: Check a document against a published schema
fn valid(schema: &str, document: &serde_json::Value) -> bool {
    // Read the schema - Purpose: The published file
    let text = std::fs::read_to_string(format!("schemas/{schema}.schema.json")).unwrap();
    // Validate - Purpose: True when the document obeys it
    jsonschema::validator_for(&serde_json::from_str(&text).unwrap()).unwrap().is_valid(document)
}

// Mark as a test - Purpose: Reports obey their schemas
#[test]
// Define the test - Purpose: Every recorded JSON output is valid
fn test_recorded_json_outputs_obey_their_schemas() {
    // Count the validated documents - Purpose: Prove that something was checked
    let mut checked = 0;
    // Look at each case - Purpose: All recorded outputs
    for case in std::fs::read_dir("conformance/cases").unwrap() {
        // Read the output - Purpose: May be text
        let output = std::fs::read_to_string(case.unwrap().path().join("expected_output.txt")).unwrap();
        // Skip text outputs - Purpose: Only JSON has a schema
        let Ok(document) = serde_json::from_str::<serde_json::Value>(&output) else { continue };
        // Choose the schema - Purpose: By command
        let schema = format!("{}_report", document["command"].as_str().unwrap());
        // Validate - Purpose: Must obey
        assert!(valid(&schema, &document), "{output}");
        // Count it - Purpose: Progress
        checked += 1;
    }
    // Check the count - Purpose: Several of each kind
    assert!(checked >= 5);
}

// Mark as a test - Purpose: Errors obey their schema
#[test]
// Define the test - Purpose: The error response is valid
fn test_error_response_obeys_its_schema() {
    // Provoke a location error - Purpose: A missing register
    let errors = run(&memory(&[]), &["history", "--register", "a.json", "--metric", "m", "--output_format", "json"]).2;
    // Validate - Purpose: Must obey
    assert!(valid("error_response", &serde_json::from_str(&errors).unwrap()));
}

// Mark as a test - Purpose: Inputs and the program agree
#[test]
// Define the test - Purpose: The register schema and the program accept and refuse the same documents
fn test_register_schema_agrees_with_the_program() {
    // List documents - Purpose: Good ones and broken ones
    let documents = [REGISTER.to_string(), REGISTER.replace("\"reason\"", "\"reson\""), REGISTER.replace("0.9,", "\"0.9\","), REGISTER.replace("\"below\"", "\"under\""), REGISTER.replace("\"2027-06-30\"", "\"\""), REGISTER.replace("\"2027-06-30\"", "null"), REGISTER.replace("\"2027-06-30\"", "\"soon\""), REGISTER.replace("/gates/accuracy_threshold", "a~2")];
    // Compare each - Purpose: Same verdict
    for text in documents {
        // Ask the program - Purpose: A schema error is code two
        let accepted = run(&memory(&[("r.json", &text)]), &["history", "--register", "r.json", "--metric", "accuracy"]).0 == 0;
        // Compare with the schema - Purpose: Agreement
        assert_eq!(accepted, valid("register", &serde_json::from_str(&text).unwrap()), "{text}");
    }
}
