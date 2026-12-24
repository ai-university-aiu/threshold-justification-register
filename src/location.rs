// Import the error helpers - Purpose: Report unusable locations
use crate::error_model::{error_model_failure, ErrorKind, Outcome};

// Derive comparing and copying - Purpose: Tests compare platforms
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the enumeration LocationPlatform - Purpose: Name every place a file can live
pub enum LocationPlatform {
    // A plain path - Purpose: The open source path
    Local,
    // A gs address - Purpose: Google Cloud Storage
    GoogleCloud,
    // An s3 address - Purpose: Amazon Simple Storage Service
    AmazonWebServices,
    // An abfss address - Purpose: Azure Blob Storage
    MicrosoftAzure,
}

// Derive comparing and copying - Purpose: Tests compare parsed locations
#[derive(Clone, Debug, PartialEq, Eq)]
// Define the structure ParsedLocation - Purpose: A location split into its parts
pub struct ParsedLocation {
    // The platform - Purpose: Chooses the adapter
    pub platform: LocationPlatform,
    // The bucket or container - Purpose: Empty for local paths
    pub container: String,
    // The Azure account named in the address - Purpose: Empty when the address names none
    pub account: String,
    // The object path or the local path - Purpose: What is read
    pub path: String,
}

// Define a function called location_failure with a message - Purpose: Every bad address is a location error
fn location_failure(message: String) -> crate::error_model::Failure {
    // Build the failure - Purpose: Exit code three
    error_model_failure(ErrorKind::Location, message)
}

// Define a function called location_split_authority with the authority text - Purpose: Read the Azure container at account form
fn location_split_authority(authority: &str, whole: &str) -> Outcome<(String, String)> {
    // Handle an address without an account - Purpose: The whole authority is the container
    let Some((container, host)) = authority.split_once('@') else { return Ok((authority.to_string(), String::new())) };
    // Require the standard host - Purpose: Never send data to an odd host
    let account = host.strip_suffix(".dfs.core.windows.net").filter(|name| !name.is_empty() && !name.contains(['.', '@', ':']));
    // Refuse other hosts - Purpose: Say what form is expected
    let account = account.ok_or_else(|| location_failure(format!("the location {whole} must name its account as account.dfs.core.windows.net")))?;
    // Return both parts - Purpose: Hand them to the parser
    Ok((container.to_string(), account.to_string()))
}

// Define a function called location_parse_cloud with a platform and the text after the scheme - Purpose: Split one cloud address
fn location_parse_cloud(platform: LocationPlatform, rest: &str, whole: &str) -> Outcome<ParsedLocation> {
    // Split at the first slash - Purpose: The authority names the container
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    // Read the account only for Azure - Purpose: Other platforms have none
    let (container, account) = if platform == LocationPlatform::MicrosoftAzure { location_split_authority(authority, whole)? } else { (authority.to_string(), String::new()) };
    // Refuse a missing or odd container - Purpose: Never guess and never accept user names or ports
    if container.is_empty() || container.contains(['@', ':', '\\']) { return Err(location_failure(format!("the location {whole} has no valid container name"))); }
    // Drop trailing slashes - Purpose: They name the same object
    let path = path.trim_end_matches('/');
    // Refuse empty and dotted segments - Purpose: A path must not climb out of its container
    if path.is_empty() || path.split('/').any(|part| matches!(part.to_ascii_lowercase().as_str(), "" | "." | ".." | "%2e" | "%2e%2e" | ".%2e" | "%2e.")) { return Err(location_failure(format!("the location {whole} names no object, or has an empty or dotted path segment"))); }
    // Return the parts - Purpose: Hand them to the adapter
    Ok(ParsedLocation { platform, container, account, path: path.to_string() })
}

// Define a function called location_parse with a text - Purpose: Decide which platform a location names
pub fn location_parse(text: &str) -> Outcome<ParsedLocation> {
    // Refuse empty text - Purpose: Never guess
    if text.trim().is_empty() { return Err(location_failure("a location must not be empty".to_string())); }
    // List the cloud schemes - Purpose: The four forms of The Portability Commandment
    let schemes = [("gs://", LocationPlatform::GoogleCloud), ("s3://", LocationPlatform::AmazonWebServices), ("abfss://", LocationPlatform::MicrosoftAzure)];
    // Look for a scheme - Purpose: Cloud addresses are split further
    for (scheme, platform) in schemes {
        // Split a matching address - Purpose: Return its parts
        if let Some(rest) = text.strip_prefix(scheme) { return location_parse_cloud(platform, rest, text); }
    }
    // Return a local location - Purpose: Everything else is a path
    Ok(ParsedLocation { platform: LocationPlatform::Local, container: String::new(), account: String::new(), path: text.to_string() })
}
