// Allow helpers that one test file does not use - Purpose: Each test file is its own program
#![allow(dead_code)]
// Import the program entry - Purpose: Run whole commands in process
use threshold_justification_register::command_line::command_line_run;
// Import the storage types - Purpose: Choose real or fake files
use threshold_justification_register::storage_adapter::{MemoryStorage, StorageAdapter};

// Set the complete register used by many tests - Purpose: One clean starting point
pub const REGISTER: &str = r#"{"schema_version":"1","entries":[{"threshold_name":"accuracy_gate","metric_name":"accuracy","comparison":"below","level":"needs_attention","value":0.9,"reason":"r","owner":"o","evidence_reference":"e","review_by":"2027-06-30","bindings":[{"file_name":"pipeline.json","pointer":"/gates/accuracy_threshold"}]}]}"#;
// Set the matching pipeline file - Purpose: Holds the registered number
pub const PIPELINE: &str = r#"{"gates":{"accuracy_threshold":0.90}}"#;

// Define a function called run with storage and arguments - Purpose: Return the code, the output and the error text
pub fn run(storage: &dyn StorageAdapter, arguments: &[&str]) -> (u8, String, String) {
    // Add the program name - Purpose: The parser expects it first
    let all: Vec<String> = std::iter::once("threshold_justification_register").chain(arguments.iter().copied()).map(str::to_string).collect();
    // Create the capture buffers - Purpose: Stand in for the streams
    let (mut output, mut errors) = (Vec::new(), Vec::new());
    // Run the command - Purpose: The real code path
    let code = command_line_run(&all, storage, &mut output, &mut errors);
    // Return everything - Purpose: Tests inspect it
    (code, String::from_utf8(output).unwrap(), String::from_utf8(errors).unwrap())
}

// Define a function called memory with names and contents - Purpose: Build a fake file system
pub fn memory(files: &[(&str, &str)]) -> MemoryStorage {
    // Start empty - Purpose: No files
    let storage = MemoryStorage::default();
    // Add each file - Purpose: As bytes
    for (name, text) in files { storage.files.borrow_mut().insert(name.to_string(), text.as_bytes().to_vec()); }
    // Return the storage - Purpose: Ready to use
    storage
}
