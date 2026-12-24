// Import the date reader - Purpose: Review and replacement dates
use crate::calendar_date::{calendar_date_parse, CalendarDate};
// Import the number reader - Purpose: Exact values
use crate::decimal_number::{decimal_number_parse, Decimal};
// Import the error helpers - Purpose: Report rule breaks
use crate::error_model::{error_model_failure, ErrorKind, Failure, Outcome};
// Import the storage door - Purpose: Read the register
use crate::storage_adapter::StorageAdapter;
// Import the document tree - Purpose: Read fields
use crate::strict_document_reading::{strict_document_reading_read, Document, Node};
// Import the set - Purpose: Names must be unique
use std::collections::BTreeSet;

// Derive comparing and copying - Purpose: Rules compare comparisons
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the enumeration Comparison - Purpose: The four ways a value can cross a threshold
pub enum Comparison {
    // Greater than - Purpose: above
    Above,
    // Greater than or equal - Purpose: at_or_above
    AtOrAbove,
    // Less than - Purpose: below
    Below,
    // Less than or equal - Purpose: at_or_below
    AtOrBelow,
}

// Implement names and tests - Purpose: Read, print and apply a comparison
impl Comparison {
    // Define a function called comparison_name - Purpose: The word used in files and reports
    pub fn comparison_name(self) -> &'static str {
        // Choose the word - Purpose: Published names
        match self { Comparison::Above => "above", Comparison::AtOrAbove => "at_or_above", Comparison::Below => "below", Comparison::AtOrBelow => "at_or_below" }
    }
    // Define a function called comparison_holds with a measured value and a threshold - Purpose: Apply the rule
    pub fn comparison_holds(self, measured: &Decimal, threshold: &Decimal) -> bool {
        // Choose the operator - Purpose: Exact decimal comparison
        match self { Comparison::Above => measured > threshold, Comparison::AtOrAbove => measured >= threshold, Comparison::Below => measured < threshold, Comparison::AtOrBelow => measured <= threshold }
    }
}

// Derive ordering - Purpose: needs_attention is worse than watch
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
// Define the enumeration Level - Purpose: The status reached when a comparison holds
pub enum Level {
    // Keep an eye on it - Purpose: watch
    Watch,
    // Act on it - Purpose: needs_attention
    NeedsAttention,
}

// Implement the name - Purpose: Read and print a level
impl Level {
    // Define a function called level_name - Purpose: The word used in files and reports
    pub fn level_name(self) -> &'static str {
        // Choose the word - Purpose: Published names
        match self { Level::Watch => "watch", Level::NeedsAttention => "needs_attention" }
    }
}

// Derive copying - Purpose: Tests build bindings
#[derive(Clone, Debug, PartialEq)]
// Define the structure Binding - Purpose: A link written by a person to one place in one file
pub struct Binding {
    // The file name - Purpose: Matched against supplied locations
    pub file_name: String,
    // The JSON Pointer - Purpose: The place inside the file
    pub pointer: String,
}

// Derive copying - Purpose: History is printed
#[derive(Clone, Debug, PartialEq)]
// Define the structure PreviousValue - Purpose: An earlier value and why it was held
pub struct PreviousValue {
    // The value - Purpose: What it was
    pub value: Decimal,
    // The reason - Purpose: Why it was held
    pub reason: String,
    // The owner - Purpose: Who held it
    pub owner: String,
    // The evidence - Purpose: What supported it
    pub evidence_reference: String,
    // The replacement date - Purpose: When it ended
    pub replaced_on: CalendarDate,
}

// Derive copying - Purpose: Tests reorder entries
#[derive(Clone, Debug, PartialEq)]
// Define the structure Entry - Purpose: One threshold, one number
pub struct Entry {
    // The unique name - Purpose: Identifies the threshold
    pub threshold_name: String,
    // The measured quantity - Purpose: Joins to the snapshot
    pub metric_name: String,
    // The comparison - Purpose: How it is crossed
    pub comparison: Comparison,
    // The level - Purpose: What crossing means
    pub level: Level,
    // The number - Purpose: The threshold itself
    pub value: Decimal,
    // Why - Purpose: Absent or blank is a finding
    pub reason: Option<String>,
    // Who - Purpose: Absent or blank is a finding
    pub owner: Option<String>,
    // Where the evidence is - Purpose: Stored, never opened
    pub evidence_reference: Option<String>,
    // When to look again - Purpose: Overdue is a finding
    pub review_by: Option<CalendarDate>,
    // The linked places - Purpose: Compared by check
    pub bindings: Vec<Binding>,
    // The earlier values - Purpose: Oldest first
    pub previous_values: Vec<PreviousValue>,
}

// Derive copying - Purpose: Tests reorder registers
#[derive(Clone, Debug, PartialEq)]
// Define the structure Register - Purpose: The source of truth
pub struct Register {
    // The words that mark threshold keys - Purpose: Drive discovery
    pub discovery_key_patterns: Vec<String>,
    // The entries - Purpose: The thresholds
    pub entries: Vec<Entry>,
}

// Define a function called register_document_fail with a place and a problem - Purpose: Every rule break names where it is
pub fn register_document_fail(place: &str, problem: &str) -> Failure {
    // Build the failure - Purpose: Exit code two
    error_model_failure(ErrorKind::Schema, format!("{place}: {problem}"))
}

// Define a function called register_document_object with a node and allowed fields - Purpose: A misspelled field must not pass unnoticed
pub fn register_document_object<'a>(node: &'a Node, allowed: &[&str], place: &str) -> Outcome<&'a Node> {
    // Require a map - Purpose: Objects only
    let Node::Map(pairs) = node else { return Err(register_document_fail(place, "must be an object")) };
    // Refuse unknown fields - Purpose: Strictness
    if let Some(pair) = pairs.iter().find(|pair| !allowed.contains(&pair.0.as_str())) { return Err(register_document_fail(place, &format!("unknown field {}", pair.0))); }
    // Return the node - Purpose: Read its fields
    Ok(node)
}

// Define a function called register_document_text with an object and a key - Purpose: A required text field
fn register_document_text(object: &Node, key: &str, place: &str) -> Outcome<String> {
    // Require text - Purpose: Numbers are not names
    match object.node_field(key) { Some(Node::Text(text)) => Ok(text.clone()), _ => Err(register_document_fail(place, &format!("{key} must be a text"))) }
}

// Define a function called register_document_optional with an object and a key - Purpose: Absent, null and blank all count as absent
fn register_document_optional(object: &Node, key: &str, place: &str) -> Outcome<Option<String>> {
    // Choose by shape - Purpose: A wrong type is a rule break
    match object.node_field(key) {
        // Missing - Purpose: A finding later
        None | Some(Node::Null) => Ok(None),
        // Text - Purpose: Blank counts as absent
        Some(Node::Text(text)) => Ok((!text.trim().is_empty()).then(|| text.clone())),
        // Anything else - Purpose: Refuse
        Some(_) => Err(register_document_fail(place, &format!("{key} must be a text"))),
    }
}

// Define a function called register_document_name with an object and a key - Purpose: Names use a small safe alphabet
pub fn register_document_name(name: &str, place: &str) -> Outcome<String> {
    // Check every character - Purpose: Letters, digits, underscore, hyphen, dot
    let good = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
    // Return or refuse - Purpose: One rule for both names
    if good { Ok(name.to_string()) } else { Err(register_document_fail(place, "a name may hold only letters, digits, underscores, hyphens and dots")) }
}

// Define a function called register_document_number with an object and a key - Purpose: A required finite decimal
fn register_document_number(object: &Node, key: &str, place: &str) -> Outcome<Decimal> {
    // Require a readable number - Purpose: Quoted text and infinity are refused
    let found = match object.node_field(key) { Some(Node::Number(text)) => decimal_number_parse(text), _ => None };
    // Return or refuse - Purpose: Name the field
    found.ok_or_else(|| register_document_fail(place, &format!("{key} must be a finite decimal number")))
}

// Define a function called register_document_date with a text and a key - Purpose: Dates must be real
fn register_document_date(text: &str, key: &str, place: &str) -> Outcome<CalendarDate> {
    // Parse or refuse - Purpose: An impossible date is a rule break
    calendar_date_parse(text).ok_or_else(|| register_document_fail(place, &format!("{key} must be a real date written as year-month-day")))
}

// Define a function called register_document_list with an object and a key - Purpose: An optional list
fn register_document_list<'a>(object: &'a Node, key: &str, place: &str) -> Outcome<Vec<&'a Node>> {
    // Choose by shape - Purpose: Absent means empty
    match object.node_field(key) { None => Ok(Vec::new()), Some(Node::List(items)) => Ok(items.iter().map(|item| &**item).collect()), _ => Err(register_document_fail(place, &format!("{key} must be a list"))) }
}

// Define a function called register_document_binding with a node - Purpose: Read one link
fn register_document_binding(node: &Node, place: &str) -> Outcome<Binding> {
    // Require the two fields only - Purpose: Strictness
    let object = register_document_object(node, &["file_name", "pointer"], place)?;
    // Read them - Purpose: Both are required
    let binding = Binding { file_name: register_document_text(object, "file_name", place)?, pointer: register_document_text(object, "pointer", place)? };
    // Refuse an empty file name - Purpose: It would match nothing
    if binding.file_name.is_empty() { return Err(register_document_fail(place, "file_name must not be empty")); }
    // Require pointer syntax - Purpose: Empty or starting with a slash, with tilde only before zero or one
    let pointer_good = (binding.pointer.is_empty() || binding.pointer.starts_with('/')) && binding.pointer.split('~').skip(1).all(|part| part.starts_with(['0', '1']));
    // Return or refuse - Purpose: A bad pointer is a rule break
    if pointer_good { Ok(binding) } else { Err(register_document_fail(place, "pointer must be a JSON Pointer")) }
}

// Define a function called register_document_previous with a node - Purpose: Read one earlier value
fn register_document_previous(node: &Node, place: &str) -> Outcome<PreviousValue> {
    // Require the five fields only - Purpose: History must be complete
    let object = register_document_object(node, &["value", "reason", "owner", "evidence_reference", "replaced_on"], place)?;
    // Read the date text - Purpose: Then check it
    let replaced = register_document_text(object, "replaced_on", place)?;
    // Return the record - Purpose: Every field required
    Ok(PreviousValue { value: register_document_number(object, "value", place)?, reason: register_document_text(object, "reason", place)?, owner: register_document_text(object, "owner", place)?, evidence_reference: register_document_text(object, "evidence_reference", place)?, replaced_on: register_document_date(&replaced, "replaced_on", place)? })
}

// Define a function called register_document_entry with a node - Purpose: Read one threshold
fn register_document_entry(node: &Node, place: &str) -> Outcome<Entry> {
    // Refuse unknown fields - Purpose: Strictness
    let object = register_document_object(node, &["threshold_name", "metric_name", "comparison", "level", "value", "reason", "owner", "evidence_reference", "review_by", "bindings", "previous_values"], place)?;
    // Read the comparison - Purpose: One of four words
    let comparison = match register_document_text(object, "comparison", place)?.as_str() { "above" => Comparison::Above, "at_or_above" => Comparison::AtOrAbove, "below" => Comparison::Below, "at_or_below" => Comparison::AtOrBelow, _ => return Err(register_document_fail(place, "comparison must be above, at_or_above, below or at_or_below")) };
    // Read the level - Purpose: One of two words
    let level = match register_document_text(object, "level", place)?.as_str() { "watch" => Level::Watch, "needs_attention" => Level::NeedsAttention, _ => return Err(register_document_fail(place, "level must be watch or needs_attention")) };
    // Read the review date - Purpose: Optional but real
    let review_by = register_document_optional(object, "review_by", place)?.map(|text| register_document_date(&text, "review_by", place)).transpose()?;
    // Read the bindings - Purpose: In file order
    let bindings = register_document_list(object, "bindings", place)?.into_iter().map(|item| register_document_binding(item, place)).collect::<Outcome<Vec<_>>>()?;
    // Read the history - Purpose: Oldest first as written
    let previous_values = register_document_list(object, "previous_values", place)?.into_iter().map(|item| register_document_previous(item, place)).collect::<Outcome<Vec<_>>>()?;
    // Read both names - Purpose: Same alphabet
    let (threshold_name, metric_name) = (register_document_name(&register_document_text(object, "threshold_name", place)?, place)?, register_document_name(&register_document_text(object, "metric_name", place)?, place)?);
    // Read the value - Purpose: Required
    let value = register_document_number(object, "value", place)?;
    // Return the entry - Purpose: Fully checked
    Ok(Entry { threshold_name, metric_name, comparison, level, value, reason: register_document_optional(object, "reason", place)?, owner: register_document_optional(object, "owner", place)?, evidence_reference: register_document_optional(object, "evidence_reference", place)?, review_by, bindings, previous_values })
}

// Define a function called register_document_patterns with the root - Purpose: Discovery must never be switched off by accident
fn register_document_patterns(root: &Node) -> Outcome<Vec<String>> {
    // Use the default when absent - Purpose: The single word threshold
    if root.node_field("discovery_key_patterns").is_none() { return Ok(vec!["threshold".to_string()]); }
    // Read each item - Purpose: Texts that are not blank
    let patterns: Option<Vec<String>> = register_document_list(root, "discovery_key_patterns", "register")?.into_iter().map(|item| match item { Node::Text(text) if !text.trim().is_empty() => Some(text.clone()), _ => None }).collect();
    // Require at least one - Purpose: An empty list would silently find nothing
    patterns.filter(|list| !list.is_empty()).ok_or_else(|| register_document_fail("register", "discovery_key_patterns must be a list of one or more texts that are not blank"))
}

// Define a function called register_document_from_node with the root - Purpose: Apply every schema rule
pub fn register_document_from_node(root: &Node) -> Outcome<Register> {
    // Require the known fields only - Purpose: Strictness
    register_document_object(root, &["schema_version", "discovery_key_patterns", "entries"], "register")?;
    // Require the version text - Purpose: Future versions must not be misread
    if root.node_field("schema_version") != Some(&Node::Text("1".to_string())) { return Err(register_document_fail("register", "schema_version must be the text 1")); }
    // Require the entries list - Purpose: A missing list is a mistake, an empty list is allowed
    if root.node_field("entries").is_none() { return Err(register_document_fail("register", "entries is required")); }
    // Read the entries - Purpose: Each names its position in errors
    let entries = register_document_list(root, "entries", "register")?.into_iter().enumerate().map(|(place, item)| register_document_entry(item, &format!("entries/{place}"))).collect::<Outcome<Vec<_>>>()?;
    // Track the names - Purpose: Find repeats
    let mut seen = BTreeSet::new();
    // Refuse a repeated name - Purpose: Names identify thresholds
    if let Some(entry) = entries.iter().find(|entry| !seen.insert(entry.threshold_name.as_str())) { return Err(register_document_fail("register", &format!("threshold_name {} is used twice", entry.threshold_name))); }
    // Return the register - Purpose: Fully checked
    Ok(Register { discovery_key_patterns: register_document_patterns(root)?, entries })
}

// Define a function called register_document_load with storage and a location - Purpose: Read and check the register
pub fn register_document_load(storage: &dyn StorageAdapter, location: &str) -> Outcome<Register> {
    // Parse the file - Purpose: Strict reading
    let Document::Single(root) = strict_document_reading_read(storage, location)? else { return Err(register_document_fail(location, "the register must be a single document")) };
    // Apply the rules - Purpose: Name the file in errors
    register_document_from_node(&root).map_err(|failure| error_model_failure(failure.kind, format!("{location}: {}", failure.message)))
}
