// Build these tests only with the cloud feature - Purpose: The default build has no cloud code
#![cfg(feature = "cloud_storage")]
// Import the shared helpers - Purpose: Run whole commands
mod common;
// Import the helpers - Purpose: Short names
use common::{run, PIPELINE, REGISTER};
// Import the store interface - Purpose: The in-memory fake store
use object_store::{memory::InMemory, path::Path, ObjectStore, ObjectStoreExt};
// Import shared pointers - Purpose: Stores are shared
use std::sync::Arc;
// Import the adapter - Purpose: The part under test
use threshold_justification_register::cloud_storage::{CloudStorage, CloudStoreFactory};
// Import the error types - Purpose: The fake returns them
use threshold_justification_register::error_model::Outcome;
// Import the location type - Purpose: The factory receives it
use threshold_justification_register::location::ParsedLocation;
// Import the door - Purpose: Call the adapter directly
use threshold_justification_register::storage_adapter::StorageAdapter;

// Define the structure Fake - Purpose: One memory store for every container
struct Fake(Arc<InMemory>);

// Implement the factory - Purpose: Replace the platforms
impl CloudStoreFactory for Fake {
    // Define opening - Purpose: Hand out the memory store
    fn cloud_storage_open_store(&self, _: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>> { Ok(self.0.clone()) }
}

// Define a function called adapter with files - Purpose: A cloud adapter over a filled memory store
fn adapter(files: &[(&str, &str)]) -> CloudStorage {
    // Create the store - Purpose: Empty
    let store = Arc::new(InMemory::new());
    // Create a runtime - Purpose: Fill the store
    let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    // Put each file - Purpose: Objects
    for (name, text) in files { runtime.block_on(store.put(&Path::from(*name), text.as_bytes().to_vec().into())).unwrap(); }
    // Return the adapter - Purpose: Ready to use
    CloudStorage::cloud_storage_new(Box::new(Fake(store))).unwrap()
}

// Mark as a test - Purpose: Whole command over the fake
#[test]
// Define the test - Purpose: Read inputs, write the report and read it back for all three forms
fn test_every_cloud_form_reads_and_writes() {
    // Try each form - Purpose: Same verdict
    for root in ["gs://bucket", "s3://bucket", "abfss://box"] {
        // Fill the store - Purpose: Register and pipeline
        let storage = adapter(&[("register.json", REGISTER), ("pipeline.json", PIPELINE)]);
        // Run the check with --out - Purpose: A cloud report
        let (code, _, errors) = run(&storage, &["check", "--register", &format!("{root}/register.json"), "--configuration", &format!("{root}/pipeline.json"), "--today", "2026-12-23", "--out", &format!("{root}/report.txt")]);
        // Check the code - Purpose: Clean
        assert_eq!(code, 0, "{errors}");
        // Read the report back - Purpose: It was written
        assert!(storage.storage_adapter_read_bytes(&format!("{root}/report.txt"), 1000).unwrap().ends_with(b"findings: 0\n"));
    }
}

// Mark as a test - Purpose: Failures
#[test]
// Define the test - Purpose: Missing and oversized objects give exit code three
fn test_missing_and_oversized_objects() {
    // Fill the store - Purpose: One object
    let storage = adapter(&[("big", "0123456789")]);
    // Check a missing object - Purpose: Location error
    assert_eq!(run(&storage, &["history", "--register", "s3://bucket/none", "--metric", "m"]).0, 3);
    // Check the limit - Purpose: Refused from its metadata
    assert!(storage.storage_adapter_read_bytes("s3://bucket/big", 9).unwrap_err().message.contains("larger"));
}
