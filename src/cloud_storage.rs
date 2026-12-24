// Import the error helpers - Purpose: Cloud failures are location errors
use crate::error_model::{error_model_failure, ErrorKind, Failure, Outcome};
// Import location parsing - Purpose: Split cloud addresses
use crate::location::{location_parse, LocationPlatform, ParsedLocation};
// Import the local adapter and the trait - Purpose: Local paths behave as before
use crate::storage_adapter::{storage_adapter_too_large, LocalStorage, StorageAdapter};
// Import the Amazon builder - Purpose: Open s3 stores
use object_store::aws::AmazonS3Builder;
// Import the Azure builder - Purpose: Open abfss stores
use object_store::azure::MicrosoftAzureBuilder;
// Import the Google pieces - Purpose: Open gs stores
use object_store::gcp::{GcpCredential, GoogleCloudStorageBuilder};
// Import the store interface - Purpose: One open source interface for all three platforms
use object_store::{path::Path as ObjectPath, ObjectStore, ObjectStoreExt};
// Import shared pointers - Purpose: Stores are shared
use std::sync::Arc;

// Define the trait CloudStoreFactory - Purpose: The seam where tests replace a platform with a fake
pub trait CloudStoreFactory {
    // Declare opening - Purpose: One store for the container of a location
    fn cloud_storage_open_store(&self, location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>>;
}

// Define the structure EnvironmentStoreFactory - Purpose: The real factory using standard credential search
pub struct EnvironmentStoreFactory;

// Define a function called cloud_storage_google_builder with an emulator host - Purpose: Honor the standard Google emulator variable
pub fn cloud_storage_google_builder(builder: GoogleCloudStorageBuilder, host: &str) -> GoogleCloudStorageBuilder {
    // Keep the real service when no host is set - Purpose: Normal use
    if host.trim().is_empty() { return builder; }
    // Add the plain web scheme to a bare host - Purpose: The convention allows host and port only
    let base = if host.contains("://") { host.to_string() } else { format!("http://{host}") };
    // Make a placeholder credential - Purpose: The client asks for one even for an emulator, and it is no secret
    let placeholder = Arc::new(object_store::StaticCredentialProvider::new(GcpCredential { bearer: "local-emulator-placeholder".to_string() }));
    // Point at the emulator - Purpose: No real credential is searched for or sent
    builder.with_base_url(&base).with_skip_signature(true).with_credentials(placeholder)
}

// Define a function called cloud_storage_setup_failure with a location - Purpose: Never copy store error text, which could name secrets
fn cloud_storage_setup_failure(location: &ParsedLocation) -> Failure {
    // Build the failure - Purpose: Tell the person what to check
    error_model_failure(ErrorKind::Location, format!("the store for {} could not be set up; check the standard credentials and settings of the platform", location.container))
}

// Implement the real factory - Purpose: Choose the platform by scheme
impl CloudStoreFactory for EnvironmentStoreFactory {
    // Define opening - Purpose: One arm per platform
    fn cloud_storage_open_store(&self, location: &ParsedLocation) -> Outcome<Arc<dyn ObjectStore>> {
        // Name the failure - Purpose: Shared by every arm
        let failed = |_| cloud_storage_setup_failure(location);
        // Choose by platform - Purpose: Each has its own builder
        match location.platform {
            // Open a Google store - Purpose: gs addresses
            LocationPlatform::GoogleCloud => {
                // Start from the environment - Purpose: Standard credential search
                let builder = cloud_storage_google_builder(GoogleCloudStorageBuilder::from_env(), &std::env::var("STORAGE_EMULATOR_HOST").unwrap_or_default());
                // Finish the store - Purpose: Name the bucket
                Ok(Arc::new(builder.with_bucket_name(&location.container).build().map_err(failed)?))
            }
            // Open an Amazon store - Purpose: s3 addresses
            LocationPlatform::AmazonWebServices => Ok(Arc::new(AmazonS3Builder::from_env().with_bucket_name(&location.container).build().map_err(failed)?)),
            // Open an Azure store - Purpose: abfss addresses
            LocationPlatform::MicrosoftAzure => {
                // Start from the environment - Purpose: Standard credential search
                let mut builder = MicrosoftAzureBuilder::from_env().with_container_name(&location.container);
                // Prefer the account in the address - Purpose: It is the most specific
                if !location.account.is_empty() { builder = builder.with_account(&location.account); }
                // Finish the store - Purpose: Same error handling
                Ok(Arc::new(builder.build().map_err(failed)?))
            }
            // Refuse local paths - Purpose: They never reach a factory
            LocationPlatform::Local => Err(cloud_storage_setup_failure(location)),
        }
    }
}

// Define a function called cloud_storage_fail with a verb, a location and an error - Purpose: A safe reason without copying error text
fn cloud_storage_fail(verb: &str, location: &str, error: &object_store::Error) -> Failure {
    // Choose a plain reason - Purpose: Three cases are enough
    let reason = match error {
        // Missing object - Purpose: The common case
        object_store::Error::NotFound { .. } => "the object was not found",
        // Refused access - Purpose: Check credentials
        object_store::Error::PermissionDenied { .. } | object_store::Error::Unauthenticated { .. } => "access was denied or credentials are missing",
        // Anything else - Purpose: Unreachable or refusing store
        _ => "the store could not be reached or refused the request",
    };
    // Build the failure - Purpose: Exit code three
    error_model_failure(ErrorKind::Location, format!("cannot {verb} {location}: {reason}"))
}

// Define the structure CloudStorage - Purpose: Serves local paths and the three cloud forms
pub struct CloudStorage {
    // The factory - Purpose: Where stores come from
    factory: Box<dyn CloudStoreFactory>,
    // The runtime - Purpose: Turns asynchronous store calls into plain calls
    runtime: tokio::runtime::Runtime,
}

// Implement the constructor and helpers - Purpose: Keep the trait short
impl CloudStorage {
    // Define a function called cloud_storage_new with a factory - Purpose: Build the adapter
    pub fn cloud_storage_new(factory: Box<dyn CloudStoreFactory>) -> Outcome<CloudStorage> {
        // Build a one thread runtime - Purpose: No extra workers
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|_| error_model_failure(ErrorKind::Internal, "the runtime for cloud storage could not start"))?;
        // Return the adapter - Purpose: Hand it over
        Ok(CloudStorage { factory, runtime })
    }

    // Define a function called cloud_storage_open with a parsed location - Purpose: Get the store and the object path
    fn cloud_storage_open(&self, parsed: &ParsedLocation) -> Outcome<(Arc<dyn ObjectStore>, ObjectPath)> {
        // Parse the object path - Purpose: The store rejects odd characters
        let path = ObjectPath::parse(&parsed.path).map_err(|_| error_model_failure(ErrorKind::Location, format!("the path {} cannot be accepted by the store", parsed.path)))?;
        // Return both - Purpose: Ready for one request
        Ok((self.factory.cloud_storage_open_store(parsed)?, path))
    }
}

// Implement the door for every location form - Purpose: The core does not know the difference
impl StorageAdapter for CloudStorage {
    // Define reading - Purpose: Check the size before and after fetching
    fn storage_adapter_read_bytes(&self, location: &str, limit: usize) -> Outcome<Vec<u8>> {
        // Parse the location - Purpose: Learn the platform
        let parsed = location_parse(location)?;
        // Use the local adapter for paths - Purpose: Unchanged behavior
        if parsed.platform == LocationPlatform::Local { return LocalStorage.storage_adapter_read_bytes(location, limit); }
        // Open the store - Purpose: Prepare the request
        let (store, path) = self.cloud_storage_open(&parsed)?;
        // Ask for the object - Purpose: The answer carries the size before the body is collected
        let found = self.runtime.block_on(store.get(&path)).map_err(|error| cloud_storage_fail("read", location, &error))?;
        // Refuse a huge object - Purpose: Its body is never fetched
        if found.meta.size > limit as u64 { return Err(storage_adapter_too_large(location, limit)); }
        // Collect the body - Purpose: Fetch the bytes
        let bytes = self.runtime.block_on(found.bytes()).map_err(|error| cloud_storage_fail("read", location, &error))?;
        // Check the true length - Purpose: A store could understate the size
        if bytes.len() > limit { return Err(storage_adapter_too_large(location, limit)); }
        // Return the bytes - Purpose: Hand them over
        Ok(bytes.to_vec())
    }
    // Define writing - Purpose: Store a report as one object
    fn storage_adapter_write_bytes(&self, location: &str, bytes: &[u8]) -> Outcome<()> {
        // Parse the location - Purpose: Learn the platform
        let parsed = location_parse(location)?;
        // Use the local adapter for paths - Purpose: Unchanged behavior
        if parsed.platform == LocationPlatform::Local { return LocalStorage.storage_adapter_write_bytes(location, bytes); }
        // Open the store - Purpose: Prepare the request
        let (store, path) = self.cloud_storage_open(&parsed)?;
        // Put the bytes - Purpose: A failure is a location error
        self.runtime.block_on(store.put(&path, bytes.to_vec().into())).map(|_| ()).map_err(|error| cloud_storage_fail("write", location, &error))
    }
}
