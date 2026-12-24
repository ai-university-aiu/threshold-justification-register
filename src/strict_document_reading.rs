// Import the number parser - Purpose: Recognize plain numbers
use crate::decimal_number::decimal_number_parse;
// Import the error helpers - Purpose: Report bad documents
use crate::error_model::{error_model_failure, ErrorKind, Failure, Outcome};
// Import the storage door - Purpose: Read the bytes
use crate::storage_adapter::StorageAdapter;
// Import the YAML event parser - Purpose: It keeps the written text of every scalar
use saphyr_parser::{Event, Parser, ScalarStyle};
// Import the maps - Purpose: Remember anchors and keys
use std::collections::{BTreeMap, BTreeSet};
// Import shared pointers - Purpose: Aliases share subtrees instead of copying them
use std::rc::Rc;

// Set the largest file read - Purpose: Bound hostile input
pub const DOCUMENT_BYTE_LIMIT: usize = 10 * 1024 * 1024;
// Set the deepest nesting - Purpose: Bound hostile input
pub const DOCUMENT_DEPTH_LIMIT: usize = 64;
// Set the most values in one document, aliases expanded - Purpose: Bound self-expanding input
pub const DOCUMENT_NODE_LIMIT: usize = 100_000;

// Derive copying - Purpose: Values are shared and compared in tests
#[derive(Clone, Debug, PartialEq)]
// Define the enumeration Node - Purpose: One tree shape for JSON and YAML
pub enum Node {
    // Nothing - Purpose: null
    Null,
    // A truth value - Purpose: true or false
    Bool(bool),
    // A number as written - Purpose: No rounding
    Number(String),
    // A text - Purpose: Strings
    Text(String),
    // A list - Purpose: Ordered values
    List(Vec<Rc<Node>>),
    // A map in file order - Purpose: Keys are unique
    Map(Vec<(String, Rc<Node>)>),
}

// Implement lookup - Purpose: Schema rules read fields by name
impl Node {
    // Define a function called node_field with a key - Purpose: Find one value of a map
    pub fn node_field(&self, key: &str) -> Option<&Node> {
        // Search a map only - Purpose: Other shapes have no fields
        match self { Node::Map(pairs) => pairs.iter().find(|pair| pair.0 == key).map(|pair| &*pair.1), _ => None }
    }
}

// Derive comparing - Purpose: Callers check which case they got
#[derive(Debug, PartialEq)]
// Define the enumeration Document - Purpose: Tell one document from a stream of several
pub enum Document {
    // Exactly one tree - Purpose: The normal case
    Single(Rc<Node>),
    // More than one YAML document - Purpose: Not supported, and never silently cut
    Several,
}

// Define a function called strict_document_reading_is_number with a plain scalar - Purpose: Recognize every way YAML writes a number
fn strict_document_reading_is_number(text: &str) -> bool {
    // Lowercase without sign - Purpose: Special forms have many spellings
    let body = text.trim_start_matches(['+', '-']).to_ascii_lowercase();
    // Accept ordinary decimals and the forms that are numbers but not usable thresholds - Purpose: So that they are reported, not ignored
    decimal_number_parse(text).is_some() || matches!(body.as_str(), ".inf" | ".nan") || body.strip_prefix("0x").is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_hexdigit())) || body.strip_prefix("0o").is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| ('0'..='7').contains(&c)))
}

// Define a function called strict_document_reading_scalar with the text and style - Purpose: Give a YAML scalar its type
fn strict_document_reading_scalar(text: &str, style: ScalarStyle, forced_text: bool) -> Node {
    // Keep quoted and tagged text as text - Purpose: Quotes mean text
    if forced_text || style != ScalarStyle::Plain { return Node::Text(text.to_string()); }
    // Resolve the plain forms - Purpose: The core rules of YAML
    match text {
        // Nothing - Purpose: null forms
        "" | "~" | "null" | "Null" | "NULL" => Node::Null,
        // True forms - Purpose: Truth value
        "true" | "True" | "TRUE" => Node::Bool(true),
        // False forms - Purpose: Truth value
        "false" | "False" | "FALSE" => Node::Bool(false),
        // Numbers - Purpose: Keep the written text
        _ if strict_document_reading_is_number(text) => Node::Number(text.to_string()),
        // Everything else - Purpose: Text
        _ => Node::Text(text.to_string()),
    }
}

// Define the structure Frame - Purpose: One open list or map while events arrive
struct Frame {
    // Whether it is a map - Purpose: Maps pair keys with values
    is_map: bool,
    // The anchor number - Purpose: Zero means none
    anchor: usize,
    // The list items - Purpose: For lists
    items: Vec<Rc<Node>>,
    // The map pairs - Purpose: For maps
    pairs: Vec<(String, Rc<Node>)>,
    // The keys seen - Purpose: Refuse repeats quickly
    seen: BTreeSet<String>,
    // The pending key - Purpose: A key waits for its value
    key: Option<String>,
    // The values inside, aliases expanded - Purpose: Enforce the node limit
    count: usize,
    // The levels below and including this one, aliases expanded - Purpose: An alias must not build a deeper tree than the limit
    height: usize,
}

// Derive an empty default - Purpose: Start with nothing
#[derive(Default)]
// Define the structure Builder - Purpose: Builds the tree from events
struct Builder {
    // The open containers - Purpose: Innermost last
    stack: Vec<Frame>,
    // Finished anchored values with their sizes and heights - Purpose: Aliases reuse them
    anchors: BTreeMap<usize, (Rc<Node>, usize, usize)>,
    // The finished roots - Purpose: One per document
    roots: Vec<Rc<Node>>,
    // The values counted so far - Purpose: Enforce the node limit
    total: usize,
}

// Define a function called strict_document_reading_limit with a message - Purpose: Passed limits make the input unreadable
pub fn strict_document_reading_limit(message: &str) -> Failure {
    // Build the failure - Purpose: Exit code three
    error_model_failure(ErrorKind::Input, message)
}

// Implement the builder - Purpose: One small step per event kind
impl Builder {
    // Define a function called builder_attach with a value, its size and its height - Purpose: Put a finished value in its parent
    fn builder_attach(&mut self, node: Rc<Node>, count: usize, height: usize) -> Outcome<()> {
        // Keep a root - Purpose: No parent is open
        let Some(frame) = self.stack.last_mut() else { self.roots.push(node); return Ok(()) };
        // Grow the size - Purpose: Aliases of the parent cost its whole content
        frame.count += count;
        // Grow the height - Purpose: The tallest child decides
        frame.height = frame.height.max(height + 1);
        // Append to a list - Purpose: Lists take every value
        if !frame.is_map { frame.items.push(node); return Ok(()); }
        // Pair a value with the waiting key - Purpose: Complete one entry
        if let Some(key) = frame.key.take() { frame.pairs.push((key, node)); return Ok(()); }
        // Read the key text - Purpose: Numbers and truth values may be keys
        let key = match &*node { Node::Text(text) | Node::Number(text) => text.clone(), Node::Bool(flag) => flag.to_string(), Node::Null => "null".to_string(), _ => return Err(strict_document_reading_limit("a list or map used as a key is not supported")) };
        // Refuse a repeated key - Purpose: One of the two values would be silently lost
        if !frame.seen.insert(key.clone()) { return Err(error_model_failure(ErrorKind::Schema, format!("the key {key} is repeated in one object"))); }
        // Hold the key - Purpose: Wait for its value
        frame.key = Some(key);
        // Report success - Purpose: Continue
        Ok(())
    }

    // Define a function called builder_count with a number of values - Purpose: Enforce the node limit
    fn builder_count(&mut self, more: usize) -> Outcome<()> {
        // Add the values - Purpose: Running total
        self.total = self.total.saturating_add(more);
        // Stop past the limit - Purpose: Bound memory and time
        if self.total > DOCUMENT_NODE_LIMIT { return Err(strict_document_reading_limit("the document holds too many values")); }
        // Report success - Purpose: Continue
        Ok(())
    }

    // Define a function called builder_open with the kind and anchor - Purpose: Start a list or map
    fn builder_open(&mut self, is_map: bool, anchor: usize) -> Outcome<()> {
        // Stop past the depth limit - Purpose: Bound recursion later
        if self.stack.len() >= DOCUMENT_DEPTH_LIMIT { return Err(strict_document_reading_limit("the document is nested too deeply")); }
        // Push the frame - Purpose: Values now go inside
        self.stack.push(Frame { is_map, anchor, items: Vec::new(), pairs: Vec::new(), seen: BTreeSet::new(), key: None, count: 1, height: 1 });
        // Count the container - Purpose: It is a value too
        self.builder_count(1)
    }

    // Define a function called builder_close - Purpose: Finish the innermost list or map
    fn builder_close(&mut self) -> Outcome<()> {
        // Take the frame - Purpose: The parser balances starts and ends
        let Some(frame) = self.stack.pop() else { return Err(strict_document_reading_limit("the document is not balanced")) };
        // Build the value - Purpose: Map or list
        let node = Rc::new(if frame.is_map { Node::Map(frame.pairs) } else { Node::List(frame.items) });
        // Remember an anchored value - Purpose: Later aliases use it
        if frame.anchor > 0 { self.anchors.insert(frame.anchor, (node.clone(), frame.count, frame.height)); }
        // Attach to the parent - Purpose: Continue outward
        self.builder_attach(node, frame.count, frame.height)
    }

    // Define a function called builder_event with one parser event - Purpose: Dispatch by kind
    fn builder_event(&mut self, event: Event<'_>) -> Outcome<()> {
        // Choose by event - Purpose: Only five kinds carry values
        match event {
            // A scalar - Purpose: Type it, remember it, attach it
            Event::Scalar(text, style, anchor, tag) => {
                // Honor the text tag - Purpose: An explicit string stays a string
                let node = Rc::new(strict_document_reading_scalar(&text, style, tag.is_some_and(|found| found.suffix == "str")));
                // Remember an anchor - Purpose: Later aliases use it
                if anchor > 0 { self.anchors.insert(anchor, (node.clone(), 1, 0)); }
                // Count and attach - Purpose: One value
                self.builder_count(1)?;
                // Attach it - Purpose: Into the parent
                self.builder_attach(node, 1, 0)
            }
            // An alias - Purpose: Reuse the anchored value and charge its full size
            Event::Alias(anchor) => {
                // Find the value - Purpose: A value cannot contain itself
                let (node, count, height) = self.anchors.get(&anchor).cloned().ok_or_else(|| strict_document_reading_limit("an alias refers to an unfinished value"))?;
                // Charge the expanded depth - Purpose: Chained aliases must not overflow the stack
                if self.stack.len() + height > DOCUMENT_DEPTH_LIMIT { return Err(strict_document_reading_limit("the document is nested too deeply")); }
                // Charge the expanded size - Purpose: Stop alias bombs
                self.builder_count(count)?;
                // Attach it - Purpose: Into the parent
                self.builder_attach(node, count, height)
            }
            // A list begins - Purpose: Open it
            Event::SequenceStart(anchor, _) => self.builder_open(false, anchor),
            // A map begins - Purpose: Open it
            Event::MappingStart(anchor, _) => self.builder_open(true, anchor),
            // A list or map ends - Purpose: Close it
            Event::SequenceEnd | Event::MappingEnd => self.builder_close(),
            // Stream markers - Purpose: They carry no value
            _ => Ok(()),
        }
    }
}

// Define a function called strict_document_reading_parse_yaml with a text - Purpose: Parse a YAML stream under the limits
pub fn strict_document_reading_parse_yaml(text: &str) -> Outcome<Document> {
    // Start the builder - Purpose: Collect the tree
    let mut builder = Builder::default();
    // Read event by event - Purpose: Limits apply as input arrives
    for item in Parser::new_from_str(text) {
        // Stop on a syntax error - Purpose: Say where it is
        let (event, _) = item.map_err(|error| strict_document_reading_limit(&format!("YAML syntax error: {error}")))?;
        // Handle the event - Purpose: Grow the tree
        builder.builder_event(event)?;
    }
    // Report several documents - Purpose: The caller decides what that means
    if builder.roots.len() > 1 { return Ok(Document::Several); }
    // Return the tree - Purpose: An empty file holds nothing
    Ok(Document::Single(builder.roots.pop().unwrap_or_else(|| Rc::new(Node::Null))))
}

// Define a function called strict_document_reading_read with storage and a location - Purpose: Read, decode and parse one file
pub fn strict_document_reading_read(storage: &dyn StorageAdapter, location: &str) -> Outcome<Document> {
    // Read the bytes - Purpose: The adapter applies the size limit
    let bytes = storage.storage_adapter_read_bytes(location, DOCUMENT_BYTE_LIMIT)?;
    // Require text - Purpose: Both formats are text
    let text = String::from_utf8(bytes).map_err(|_| strict_document_reading_limit(&format!("{location} is not UTF-8 text")))?;
    // Drop a byte order mark - Purpose: Some editors add one
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    // Choose the grammar by name - Purpose: JSON files follow JSON rules
    let parsed = if location.to_ascii_lowercase().ends_with(".json") { crate::strict_json_reading::strict_json_reading_parse(text) } else { strict_document_reading_parse_yaml(text) };
    // Name the file in errors - Purpose: The person must know which one
    parsed.map_err(|failure| error_model_failure(failure.kind, format!("{location}: {}", failure.message)))
}
