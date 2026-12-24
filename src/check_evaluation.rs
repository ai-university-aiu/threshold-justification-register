// Import the date - Purpose: Today is an argument
use crate::calendar_date::CalendarDate;
// Import file reading rules - Purpose: Pointers and discovery
use crate::configuration_reading::{configuration_reading_candidates, configuration_reading_extract, configuration_reading_resolve, Extracted};
// Import the error helpers - Purpose: Ambiguous bindings are configuration errors
use crate::error_model::{error_model_failure, ErrorKind, Outcome};
// Import the register types - Purpose: What is checked
use crate::register_document::{Binding, Entry, Register};
// Import the storage door - Purpose: Read the files
use crate::storage_adapter::StorageAdapter;
// Import the reader - Purpose: Strict parsing
use crate::strict_document_reading::{strict_document_reading_read, Document, Node};
// Import the set - Purpose: Remember covered places
use std::collections::BTreeSet;
// Import shared pointers - Purpose: Trees are shared
use std::rc::Rc;

// Derive ordering - Purpose: The field order below is the published sort order
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
// Define the structure Finding - Purpose: One problem
pub struct Finding {
    // The entry name - Purpose: Empty when no entry is involved
    pub threshold_name: String,
    // The kind - Purpose: A stable word
    pub finding_kind: &'static str,
    // The file - Purpose: Empty when no file is involved
    pub file_name: String,
    // The place - Purpose: A JSON Pointer
    pub pointer: String,
    // The value in the register - Purpose: For mismatches
    pub register_value: Option<String>,
    // The text in the file - Purpose: For mismatches
    pub file_value: Option<String>,
}

// Define the structure ConfigurationFile - Purpose: One supplied file, parsed or marked unsupported
pub struct ConfigurationFile {
    // The location as given - Purpose: Bindings match it
    pub location: String,
    // The tree, or nothing - Purpose: Nothing means unsupported
    pub root: Option<Rc<Node>>,
}

// Define the structure CheckReport - Purpose: Everything the check command says
#[derive(Debug, PartialEq)]
// Define its fields - Purpose: Counts make an empty check visible
pub struct CheckReport {
    // The date used - Purpose: Reproducibility
    pub today: CalendarDate,
    // Whether bindings were skipped - Purpose: Visible in the report
    pub register_only: bool,
    // Entries examined - Purpose: An empty register says zero
    pub entries_checked: usize,
    // Bindings compared with a file - Purpose: Honest count
    pub bindings_checked: usize,
    // Bindings not compared - Purpose: Never silent
    pub bindings_not_checked: usize,
    // Files supplied - Purpose: Honest count
    pub files_supplied: usize,
    // The discovery words used - Purpose: Shows what was looked for
    pub discovery_key_patterns: Vec<String>,
    // The problems - Purpose: Sorted
    pub findings: Vec<Finding>,
}

// Define a function called check_evaluation_load with storage and locations - Purpose: Read every supplied file
pub fn check_evaluation_load(storage: &dyn StorageAdapter, locations: &[String]) -> Outcome<Vec<ConfigurationFile>> {
    // Collect the files - Purpose: In the order given
    let mut files = Vec::new();
    // Read each one - Purpose: A broken file stops the run
    for location in locations {
        // Recognize the format by name - Purpose: Only JSON and YAML are read
        let lower = location.to_ascii_lowercase();
        // Read a supported name - Purpose: Several documents are not supported
        let root = if [".yaml", ".yml", ".json"].iter().any(|end| lower.ends_with(end)) {
            // Parse it - Purpose: Strictly
            match strict_document_reading_read(storage, location)? { Document::Single(root) => Some(root), Document::Several => None }
        // Otherwise mark it unsupported - Purpose: Other formats are not read
        } else { None };
        // Keep it - Purpose: Unsupported files are reported later
        files.push(ConfigurationFile { location: location.clone(), root });
    }
    // Return the files - Purpose: Ready to check
    Ok(files)
}

// Define a function called check_evaluation_completeness with an entry and today - Purpose: A reason travels with its number
pub fn check_evaluation_completeness(entry: &Entry, today: CalendarDate, findings: &mut Vec<Finding>) {
    // Make a finding for this entry - Purpose: Shared shape
    let finding = |kind| Finding { threshold_name: entry.threshold_name.clone(), finding_kind: kind, ..Finding::default() };
    // List the four required facts - Purpose: Each has its own word
    let present = [("missing_reason", entry.reason.is_some()), ("missing_owner", entry.owner.is_some()), ("missing_evidence_reference", entry.evidence_reference.is_some()), ("missing_review_by", entry.review_by.is_some())];
    // Report the absent ones - Purpose: One finding each
    findings.extend(present.iter().filter(|fact| !fact.1).map(|fact| finding(fact.0)));
    // Report an overdue review - Purpose: A review due today is not overdue
    if entry.review_by.is_some_and(|date| date < today) { findings.push(finding("expired_review_by")); }
}

// Define a function called check_evaluation_describe with a node - Purpose: Show what a file holds in one short text
fn check_evaluation_describe(node: &Node) -> String {
    // Choose by shape - Purpose: Containers are only named
    match node { Node::Number(text) | Node::Text(text) => text.chars().take(100).collect(), Node::Bool(flag) => flag.to_string(), Node::Null => "null".to_string(), Node::List(_) => "a list".to_string(), Node::Map(_) => "an object".to_string() }
}

// Define a function called check_evaluation_matches with a location and a file name - Purpose: A file name may be a path ending
pub fn check_evaluation_matches(location: &str, file_name: &str) -> bool {
    // Accept the whole location or a whole trailing part - Purpose: Never half a name
    location == file_name || location.ends_with(&format!("/{file_name}"))
}

// Define a function called check_evaluation_binding with an entry, a binding and the files - Purpose: Compare one linked place
pub fn check_evaluation_binding(entry: &Entry, binding: &Binding, files: &[ConfigurationFile], covered: &mut BTreeSet<(String, String)>, findings: &mut Vec<Finding>) -> Outcome<bool> {
    // Make a finding for this binding - Purpose: Shared shape
    let finding = |kind, file_value: Option<String>| Finding { threshold_name: entry.threshold_name.clone(), finding_kind: kind, file_name: binding.file_name.clone(), pointer: binding.pointer.clone(), register_value: Some(entry.value.to_string()), file_value };
    // Find the files that match - Purpose: Exactly one must
    let matching: Vec<&ConfigurationFile> = files.iter().filter(|file| check_evaluation_matches(&file.location, &binding.file_name)).collect();
    // Refuse ambiguity - Purpose: Never guess which file was meant
    if matching.len() > 1 { return Err(error_model_failure(ErrorKind::Configuration, format!("the binding file name {} matches more than one supplied file", binding.file_name))); }
    // Report a missing file - Purpose: Never skip silently
    let Some(file) = matching.first() else { findings.push(finding("binding_file_not_supplied", None)); return Ok(false) };
    // Skip an unsupported file - Purpose: It already has its own finding
    let Some(root) = &file.root else { return Ok(false) };
    // Follow the pointer - Purpose: A missing place is a finding
    let Some(node) = configuration_reading_resolve(root, &binding.pointer) else { findings.push(finding("binding_missing", None)); return Ok(true) };
    // Mark the place - Purpose: Discovery must not report it again
    covered.insert((file.location.clone(), binding.pointer.clone()));
    // Show the file text - Purpose: For the finding
    let shown = Some(check_evaluation_describe(node));
    // Compare - Purpose: Number first, then operator
    match configuration_reading_extract(node) {
        // Unreadable - Purpose: Reported
        Extracted::Unsupported => findings.push(finding("unsupported_binding_value", shown)),
        // Readable - Purpose: Two separate rules
        Extracted::Threshold(number, operator) => {
            // Compare the numbers - Purpose: Exact decimals
            if number != entry.value { findings.push(finding("value_mismatch", shown.clone())); }
            // Compare the operator - Purpose: Only when one is written
            if operator.is_some_and(|found| found != entry.comparison) { findings.push(finding("comparison_mismatch", shown)); }
        }
    }
    // Report that a file was compared - Purpose: For the count
    Ok(true)
}

// Define a function called check_evaluation_discover with the files - Purpose: Find thresholds nobody registered
fn check_evaluation_discover(register: &Register, files: &[ConfigurationFile], covered: &BTreeSet<(String, String)>, findings: &mut Vec<Finding>) {
    // Look at each file - Purpose: Unsupported ones are reported once
    for file in files {
        // Report an unsupported file - Purpose: Never skip silently
        let Some(root) = &file.root else { findings.push(Finding { finding_kind: "unsupported_file", file_name: file.location.clone(), ..Finding::default() }); continue };
        // Look at each uncovered candidate - Purpose: Covered places are already compared
        for candidate in configuration_reading_candidates(root, &register.discovery_key_patterns) {
            // Skip covered places - Purpose: No double report
            if covered.contains(&(file.location.clone(), candidate.pointer.clone())) { continue; }
            // Choose the kind - Purpose: Unreadable or unregistered
            let kind = if candidate.supported { "unregistered_threshold" } else { "unsupported_binding_value" };
            // Show the file text - Purpose: Help the person register it
            let file_value = configuration_reading_resolve(root, &candidate.pointer).map(check_evaluation_describe);
            // Keep the finding - Purpose: One per place
            findings.push(Finding { finding_kind: kind, file_name: file.location.clone(), pointer: candidate.pointer, file_value, ..Finding::default() });
        }
    }
}

// Define a function called check_evaluation_run with the register and the files - Purpose: Apply every check rule
pub fn check_evaluation_run(register: &Register, files: &[ConfigurationFile], today: CalendarDate, register_only: bool) -> Outcome<CheckReport> {
    // Start the collections - Purpose: Findings and covered places
    let (mut findings, mut covered, mut checked, mut total) = (Vec::new(), BTreeSet::new(), 0, 0);
    // Examine each entry - Purpose: Completeness, then bindings
    for entry in &register.entries {
        // Check the facts - Purpose: Reason, owner, evidence, date
        check_evaluation_completeness(entry, today, &mut findings);
        // Check each link - Purpose: Unless the person asked for the register only
        for binding in &entry.bindings {
            // Count it - Purpose: The report states how many were skipped
            total += 1;
            // Compare it - Purpose: Count the comparisons made
            if !register_only && check_evaluation_binding(entry, binding, files, &mut covered, &mut findings)? { checked += 1; }
        }
    }
    // Look for unregistered thresholds - Purpose: In every supplied file
    check_evaluation_discover(register, files, &covered, &mut findings);
    // Sort and remove exact repeats - Purpose: A fixed order that does not depend on entry order
    findings.sort();
    // Remove repeats - Purpose: A binding written twice is one problem
    findings.dedup();
    // Return the report - Purpose: Nothing is written here
    Ok(CheckReport { today, register_only, entries_checked: register.entries.len(), bindings_checked: checked, bindings_not_checked: total - checked, files_supplied: files.len(), discovery_key_patterns: register.discovery_key_patterns.clone(), findings })
}
