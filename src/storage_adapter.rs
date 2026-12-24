// Import the error helpers - Purpose: Report unreadable locations
use crate::error_model::{error_model_failure, ErrorKind, Outcome};
// Import location parsing - Purpose: Refuse cloud addresses honestly
use crate::location::{location_parse, LocationPlatform};
// Import interior mutability - Purpose: The fake records its calls
use std::cell::RefCell;
// Import the ordered map - Purpose: The fake keeps its files here
use std::collections::BTreeMap;
// Import the reader trait - Purpose: Read a file up to a limit
use std::io::Read;

// Define the trait StorageAdapter - Purpose: The only door through which the core touches files
pub trait StorageAdapter {
    // Declare reading - Purpose: Fetch a file and refuse one larger than the limit
    fn storage_adapter_read_bytes(&self, location: &str, limit: usize) -> Outcome<Vec<u8>>;
    // Declare writing - Purpose: Store a report
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()>;
}

// Define a function called storage_adapter_too_large with a location and a limit - Purpose: One message for every adapter
pub fn storage_adapter_too_large(location: &str, limit: usize) -> crate::error_model::Failure {
    // Build the failure - Purpose: A huge file is unreadable input
    error_model_failure(ErrorKind::Input, format!("{location} is larger than the limit of {limit} bytes"))
}

// Define a function called storage_adapter_local_path with a location - Purpose: The plain adapter has no cloud part
fn storage_adapter_local_path(location: &str) -> Outcome<String> {
    // Parse the location - Purpose: Learn its platform
    let parsed = location_parse(location)?;
    // Refuse cloud addresses - Purpose: A build without the feature exits with code two and names it
    if parsed.platform != LocationPlatform::Local { return Err(error_model_failure(ErrorKind::Configuration, format!("the location {location} needs a program built with the feature cloud_storage"))); }
    // Return the path - Purpose: Hand it to the caller
    Ok(parsed.path)
}

// Define the structure LocalStorage - Purpose: The always built local file implementation
pub struct LocalStorage;

// Implement the door for local files - Purpose: Read and write on this machine
impl StorageAdapter for LocalStorage {
    // Define reading - Purpose: Never read more than the limit
    fn storage_adapter_read_bytes(&self, location: &str, limit: usize) -> Outcome<Vec<u8>> {
        // Require a local path - Purpose: This adapter has no cloud part
        let path = storage_adapter_local_path(location)?;
        // Build the read failure - Purpose: Name the location and the reason
        let failed = |error: std::io::Error| error_model_failure(ErrorKind::Location, format!("cannot read {location}: {error}"));
        // Create the buffer - Purpose: Collect the bytes
        let mut bytes = Vec::new();
        // Read at most one byte past the limit - Purpose: Endless files stop here
        std::fs::File::open(path).map_err(failed)?.take(limit as u64 + 1).read_to_end(&mut bytes).map_err(failed)?;
        // Refuse a file over the limit - Purpose: Bound hostile input
        if bytes.len() > limit { return Err(storage_adapter_too_large(location, limit)); }
        // Return the bytes - Purpose: Hand them to the parser
        Ok(bytes)
    }
    // Define writing - Purpose: Write the whole report
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Require a local path - Purpose: This adapter has no cloud part
        let path = storage_adapter_local_path(location)?;
        // Write the file - Purpose: A failure is a location error
        std::fs::write(path, bytes).map_err(|error| error_model_failure(ErrorKind::Location, format!("cannot write {location}: {error}")))
    }
}

// Derive an empty default - Purpose: Tests start with no files
#[derive(Default)]
// Define the structure MemoryStorage - Purpose: A fake adapter for London School tests
pub struct MemoryStorage {
    // The files - Purpose: Location to bytes
    pub files: RefCell<BTreeMap<String, Vec<u8>>>,
    // The calls - Purpose: Tests check the conversation
    pub calls: RefCell<Vec<String>>,
}

// Implement the door in memory - Purpose: Test without a disk
impl StorageAdapter for MemoryStorage {
    // Define reading - Purpose: Record and answer
    fn storage_adapter_read_bytes(&self, location: &str, limit: usize) -> Outcome<Vec<u8>> {
        // Record the call - Purpose: Tests check it
        self.calls.borrow_mut().push(format!("read {location}"));
        // Find the file - Purpose: A missing file is a location error
        let bytes = self.files.borrow().get(location).cloned().ok_or_else(|| error_model_failure(ErrorKind::Location, format!("cannot read {location}")))?;
        // Apply the limit - Purpose: Behave like the real adapters
        if bytes.len() > limit { return Err(storage_adapter_too_large(location, limit)); }
        // Return the bytes - Purpose: Hand them over
        Ok(bytes)
    }
    // Define writing - Purpose: Record and keep
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Record the call - Purpose: Tests check it
        self.calls.borrow_mut().push(format!("write {location}"));
        // Keep the bytes - Purpose: Tests read them back
        self.files.borrow_mut().insert(location.to_string(), bytes.to_vec());
        // Report success - Purpose: Memory cannot fail
        Ok(())
    }
}
