// Offer the error kinds - Purpose: Every module reports failures the same way
pub mod error_model;
// Offer location parsing - Purpose: Local paths and three cloud address forms
pub mod location;
// Offer the storage door - Purpose: The only way the core touches stored files
pub mod storage_adapter;
// Build the next module only with its feature - Purpose: The default build holds no cloud code
#[cfg(feature = "cloud_storage")]
// Offer the cloud adapter - Purpose: Read and write gs, s3 and abfss locations
pub mod cloud_storage;
// Offer exact decimals - Purpose: Compare numbers without binary rounding
pub mod decimal_number;
// Offer calendar dates - Purpose: Order review dates without reading a clock
pub mod calendar_date;
// Offer the document tree - Purpose: One shape for JSON and YAML, with limits and no repeated keys
pub mod strict_document_reading;
// Offer the strict JSON reader - Purpose: JSON files are held to the JSON grammar
pub mod strict_json_reading;
// Offer the register - Purpose: Fields and schema rules of the register file
pub mod register_document;
// Offer configuration reading - Purpose: Pointers, comparison texts and discovery
pub mod configuration_reading;
// Offer the check rules - Purpose: Compare the register with the files
pub mod check_evaluation;
// Offer the status rules - Purpose: Turn measured values into status words
pub mod status_rendering;
// Offer the history view - Purpose: Show earlier values and their reasons
pub mod history_listing;
// Offer the report writer - Purpose: Text and JSON output forms
pub mod report_writer;
// Offer the command line - Purpose: Arguments in, exit code out
pub mod command_line;
