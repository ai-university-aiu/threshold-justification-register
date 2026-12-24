// Derive comparing and copying - Purpose: Tests compare kinds
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the enumeration ErrorKind - Purpose: Name every way a run can fail
pub enum ErrorKind {
    // Bad arguments or settings - Purpose: Exit code two
    Configuration,
    // A document that breaks its rules - Purpose: Exit code two
    Schema,
    // A document that cannot be parsed or is too large - Purpose: Exit code three
    Input,
    // A location that cannot be read or written - Purpose: Exit code three
    Location,
    // A fault inside the tool - Purpose: Exit code four
    Internal,
}

// Derive comparing and copying - Purpose: Tests inspect failures
#[derive(Clone, Debug, PartialEq, Eq)]
// Define the structure Failure - Purpose: One error with its kind and short message
pub struct Failure {
    // The kind - Purpose: Chooses the exit code
    pub kind: ErrorKind,
    // The message - Purpose: Tells the person what to fix
    pub message: String,
}

// Define the type Outcome - Purpose: Every fallible function returns this shape
pub type Outcome<T> = Result<T, Failure>;

// Define a function called error_model_failure with a kind and a message - Purpose: Build a failure in one call
pub fn error_model_failure(kind: ErrorKind, message: impl Into<String>) -> Failure {
    // Return the failure - Purpose: Hand it to the caller
    Failure { kind, message: message.into() }
}

// Define a function called error_model_exit_code with a kind - Purpose: Map failures to the published exit codes
pub fn error_model_exit_code(kind: ErrorKind) -> u8 {
    // Choose by kind - Purpose: The codes are part of the contract
    match kind {
        // Configuration and schema - Purpose: Code two
        ErrorKind::Configuration | ErrorKind::Schema => 2,
        // Unreadable input - Purpose: Code three
        ErrorKind::Input | ErrorKind::Location => 3,
        // Internal - Purpose: Code four
        ErrorKind::Internal => 4,
    }
}

// Define a function called error_model_name with a kind - Purpose: Name the error in JSON output
pub fn error_model_name(kind: ErrorKind) -> &'static str {
    // Choose by kind - Purpose: Stable names
    match kind {
        // Configuration - Purpose: Published name
        ErrorKind::Configuration => "configuration_error",
        // Schema - Purpose: Published name
        ErrorKind::Schema => "schema_error",
        // Input - Purpose: Published name
        ErrorKind::Input => "input_error",
        // Location - Purpose: Published name
        ErrorKind::Location => "location_error",
        // Internal - Purpose: Published name
        ErrorKind::Internal => "internal_error",
    }
}
