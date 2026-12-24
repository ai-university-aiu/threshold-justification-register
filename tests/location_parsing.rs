// Import the parts under test - Purpose: Address parsing
use threshold_justification_register::location::{location_parse, LocationPlatform};

// Mark as a test - Purpose: The four forms
#[test]
// Define the test - Purpose: Each address form is split into its parts
fn test_four_address_forms_are_parsed() {
    // Parse each form - Purpose: Platform, container, account and path
    let parts = |text: &str| { let found = location_parse(text).unwrap(); (found.platform, found.container, found.account, found.path) };
    // Check the local path - Purpose: Kept whole
    assert_eq!(parts("a/b.yaml"), (LocationPlatform::Local, "".into(), "".into(), "a/b.yaml".into()));
    // Check Google and Amazon - Purpose: Bucket and path
    assert_eq!((parts("gs://b/x/y").0, parts("s3://b/x/").3), (LocationPlatform::GoogleCloud, "x".to_string()));
    // Check Azure - Purpose: Container and account
    assert_eq!(parts("abfss://box@name.dfs.core.windows.net/r.json"), (LocationPlatform::MicrosoftAzure, "box".into(), "name".into(), "r.json".into()));
}

// Mark as a test - Purpose: Bad addresses
#[test]
// Define the test - Purpose: Traversal, odd hosts and missing parts are refused
fn test_bad_addresses_are_refused() {
    // List bad addresses - Purpose: One rule each
    for text in ["", "s3://", "s3://bucket", "s3://bucket/a/../b", "gs://bucket/a//b", "gs://bucket/%2e%2e/b", "s3://user@bucket/a", "abfss://box@evil.example/r", "abfss://box@.dfs.core.windows.net/r"] { assert!(location_parse(text).is_err(), "{text}"); }
}
