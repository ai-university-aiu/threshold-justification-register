// Import the number reader - Purpose: Exact measured values
use crate::decimal_number::{decimal_number_parse, Decimal};
// Import the error helpers - Purpose: Report snapshot rule breaks
use crate::error_model::Outcome;
// Import register types and rules - Purpose: Shared strictness
use crate::register_document::{register_document_fail, register_document_name, register_document_object, Level, Register};
// Import the storage door - Purpose: Read the snapshot
use crate::storage_adapter::StorageAdapter;
// Import the reader - Purpose: Strict parsing
use crate::strict_document_reading::{strict_document_reading_read, Document, Node};
// Import the ordered collections - Purpose: Metrics are listed in name order
use std::collections::{BTreeMap, BTreeSet};

// Derive comparing - Purpose: Tests check statuses
#[derive(Debug, PartialEq)]
// Define the structure StatusItem - Purpose: One plain word per metric
pub struct StatusItem {
    // The metric - Purpose: Sorted by it
    pub metric_name: String,
    // The word - Purpose: healthy, watch, needs_attention, unknown or unregistered
    pub status: &'static str,
    // Why there is no judgement - Purpose: metric_missing or unregistered_metric
    pub reason: Option<&'static str>,
    // The measured value - Purpose: Absent when not measured
    pub value: Option<String>,
    // The entries whose comparison held - Purpose: Traceable
    pub held_thresholds: Vec<String>,
}

// Define a function called status_rendering_load with storage and a location - Purpose: Read the snapshot strictly
pub fn status_rendering_load(storage: &dyn StorageAdapter, location: &str) -> Outcome<BTreeMap<String, Decimal>> {
    // Require one document - Purpose: Nothing is silently cut
    let Document::Single(root) = strict_document_reading_read(storage, location)? else { return Err(register_document_fail(location, "the snapshot must be a single document")) };
    // Require the two fields only - Purpose: Strictness
    register_document_object(&root, &["schema_version", "metrics"], location)?;
    // Require the version text - Purpose: Future versions must not be misread
    if root.node_field("schema_version") != Some(&Node::Text("1".to_string())) { return Err(register_document_fail(location, "schema_version must be the text 1")); }
    // Require the metrics map - Purpose: Name to number
    let Some(Node::Map(pairs)) = root.node_field("metrics") else { return Err(register_document_fail(location, "metrics must be an object")) };
    // Read each metric - Purpose: Finite numbers only
    let read = |pair: &(String, std::rc::Rc<Node>)| {
        // Require a number - Purpose: Text and infinity are refused
        let number = match &*pair.1 { Node::Number(text) => decimal_number_parse(text), _ => None };
        // Return the pair - Purpose: Check the name too
        Ok((register_document_name(&pair.0, location)?, number.ok_or_else(|| register_document_fail(location, &format!("metric {} must be a finite number", pair.0)))?))
    };
    // Collect the metrics - Purpose: Sorted by name
    pairs.iter().map(read).collect()
}

// Define a function called status_rendering_judge with a metric and its value - Purpose: Take the worst level that holds
fn status_rendering_judge(register: &Register, name: &str, measured: &Decimal) -> (&'static str, Vec<String>) {
    // Find the entries that hold - Purpose: Same metric and true comparison
    let holding: Vec<_> = register.entries.iter().filter(|entry| entry.metric_name == name && entry.comparison.comparison_holds(measured, &entry.value)).collect();
    // Take the worst level - Purpose: needs_attention beats watch
    let status = holding.iter().map(|entry| entry.level).max().map_or("healthy", Level::level_name);
    // Sort the names - Purpose: Entry order must not matter
    let mut names: Vec<String> = holding.iter().map(|entry| entry.threshold_name.clone()).collect();
    // Order them - Purpose: Deterministic
    names.sort();
    // Return both - Purpose: Word and evidence
    (status, names)
}

// Define a function called status_rendering_run with the register and the snapshot - Purpose: One status per metric of either side
pub fn status_rendering_run(register: &Register, snapshot: &BTreeMap<String, Decimal>) -> Vec<StatusItem> {
    // Collect the registered metrics - Purpose: They must all appear
    let registered: BTreeSet<&str> = register.entries.iter().map(|entry| entry.metric_name.as_str()).collect();
    // Join both sides - Purpose: Sorted union
    let names: BTreeSet<&str> = registered.iter().copied().chain(snapshot.keys().map(String::as_str)).collect();
    // Judge each name - Purpose: Three cases
    let judge = |name: &str| {
        // Read the value - Purpose: May be absent
        let measured = snapshot.get(name);
        // Choose the case - Purpose: Unregistered, missing or judged
        let (status, reason, held) = match measured {
            // Not in the register - Purpose: Reported
            _ if !registered.contains(name) => ("unregistered", Some("unregistered_metric"), Vec::new()),
            // Not measured - Purpose: Unknown is never healthy
            None => ("unknown", Some("metric_missing"), Vec::new()),
            // Measured - Purpose: Apply the rules
            Some(value) => { let (status, held) = status_rendering_judge(register, name, value); (status, None, held) }
        };
        // Return the item - Purpose: One line of the report
        StatusItem { metric_name: name.to_string(), status, reason, value: measured.map(Decimal::to_string), held_thresholds: held }
    };
    // Build the list - Purpose: In name order
    names.into_iter().map(judge).collect()
}

// Define a function called status_rendering_needs_attention with the items - Purpose: Decide the exit code
pub fn status_rendering_needs_attention(items: &[StatusItem]) -> bool {
    // Watch and healthy pass - Purpose: Everything else fails the build
    items.iter().any(|item| !matches!(item.status, "healthy" | "watch"))
}
