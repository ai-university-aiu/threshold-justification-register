// Import the number reader - Purpose: Exact values
use crate::decimal_number::{decimal_number_parse, Decimal};
// Import the comparison names - Purpose: Operators map to comparisons
use crate::register_document::Comparison;
// Import the tree - Purpose: Walk documents
use crate::strict_document_reading::Node;

// Derive comparing - Purpose: Tests check the reading
#[derive(Debug, PartialEq)]
// Define the enumeration Extracted - Purpose: What one place in a file says
pub enum Extracted {
    // A number, perhaps with an operator - Purpose: Comparable
    Threshold(Decimal, Option<Comparison>),
    // Something else - Purpose: Reported, never guessed
    Unsupported,
}

// Define the structure Candidate - Purpose: A place that looks like a threshold
pub struct Candidate {
    // The JSON Pointer - Purpose: Where it is
    pub pointer: String,
    // Whether it can be read - Purpose: Chooses the finding kind
    pub supported: bool,
}

// Define a function called configuration_reading_text with a text - Purpose: Read a bare number or a single comparison at the end
fn configuration_reading_text(text: &str) -> Extracted {
    // Trim spaces - Purpose: They carry no meaning
    let text = text.trim();
    // Accept a bare number - Purpose: A quoted number
    if let Some(number) = decimal_number_parse(text) { return Extracted::Threshold(number, None); }
    // Find the first operator character - Purpose: Everything before it is a name
    let Some(start) = text.find(['<', '>']) else { return Extracted::Unsupported };
    // Refuse arrows and unusual operators - Purpose: => and -> and != are not comparisons
    if text[..start].ends_with(['=', '!', '-']) { return Extracted::Unsupported; }
    // Read the operator and the rest - Purpose: An equals sign may follow
    let (greater, after) = (text.as_bytes()[start] == b'>', &text[start + 1..]);
    // Split the equals sign - Purpose: Four operators
    let (inclusive, rest) = match after.strip_prefix('=') { Some(rest) => (true, rest), None => (false, after) };
    // Map to a comparison - Purpose: Same words as the register
    let comparison = match (greater, inclusive) { (true, false) => Comparison::Above, (true, true) => Comparison::AtOrAbove, (false, false) => Comparison::Below, (false, true) => Comparison::AtOrBelow };
    // Require a number to the end - Purpose: Joined conditions are unsupported
    decimal_number_parse(rest.trim()).map_or(Extracted::Unsupported, |number| Extracted::Threshold(number, Some(comparison)))
}

// Define a function called configuration_reading_extract with a node - Purpose: Read one place
pub fn configuration_reading_extract(node: &Node) -> Extracted {
    // Choose by shape - Purpose: Numbers and texts only
    match node {
        // A number - Purpose: Infinity and unusual bases are unsupported
        Node::Number(text) => decimal_number_parse(text).map_or(Extracted::Unsupported, |number| Extracted::Threshold(number, None)),
        // A text - Purpose: May hold an operator
        Node::Text(text) => configuration_reading_text(text),
        // Anything else - Purpose: Not a threshold
        _ => Extracted::Unsupported,
    }
}

// Define a function called configuration_reading_escape with a key - Purpose: JSON Pointer escaping
pub fn configuration_reading_escape(key: &str) -> String {
    // Escape tilde first - Purpose: Then slash
    key.replace('~', "~0").replace('/', "~1")
}

// Define a function called configuration_reading_resolve with a root and a pointer - Purpose: Follow a JSON Pointer
pub fn configuration_reading_resolve<'a>(root: &'a Node, pointer: &str) -> Option<&'a Node> {
    // Start at the root - Purpose: The empty pointer names it
    let mut node = root;
    // Follow each step - Purpose: One level at a time
    for step in pointer.split('/').skip(1) {
        // Undo the escapes - Purpose: Slash first, then tilde
        let step = step.replace("~1", "/").replace("~0", "~");
        // Move down - Purpose: By key or by plain index
        node = match node {
            // A map - Purpose: By key
            Node::Map(_) => node.node_field(&step)?,
            // A list - Purpose: Index without leading zeros or signs
            Node::List(items) if step == "0" || (!step.starts_with(['0', '+']) && !step.is_empty()) => items.get(step.parse::<usize>().ok()?)?,
            // A scalar - Purpose: Nothing below it
            _ => return None,
        };
    }
    // Return the place - Purpose: Found
    Some(node)
}

// Define a function called configuration_reading_walk with the state of a walk - Purpose: Visit every scalar once in document order
fn configuration_reading_walk(node: &Node, pointer: &mut String, marked: bool, patterns: &[String], found: &mut Vec<Candidate>) {
    // Remember the length - Purpose: Restore the pointer after each child
    let length = pointer.len();
    // Choose by shape - Purpose: Containers are entered, scalars are judged
    match node {
        // A map - Purpose: A matching key marks everything below it
        Node::Map(pairs) => for (key, child) in pairs {
            // Extend the pointer - Purpose: Name the child
            pointer.push('/');
            // Add the escaped key - Purpose: Pointer syntax
            pointer.push_str(&configuration_reading_escape(key));
            // Match without regard to letter case - Purpose: Threshold and THRESHOLD must not slip by
            let matches = marked || patterns.iter().any(|pattern| key.to_lowercase().contains(&pattern.to_lowercase()));
            // Visit the child - Purpose: Recursion is bounded by the depth limit
            configuration_reading_walk(child, pointer, matches, patterns, found);
            // Restore the pointer - Purpose: Next sibling
            pointer.truncate(length);
        },
        // A list - Purpose: Indexes are not keys
        Node::List(items) => for (place, child) in items.iter().enumerate() {
            // Extend the pointer - Purpose: Name the item
            pointer.push('/');
            // Add the index - Purpose: Pointer syntax
            pointer.push_str(&place.to_string());
            // Visit the item - Purpose: The mark carries down
            configuration_reading_walk(child, pointer, marked, patterns, found);
            // Restore the pointer - Purpose: Next item
            pointer.truncate(length);
        },
        // A scalar under a marked key - Purpose: Judge it
        _ if marked => {
            // Read it - Purpose: Number or comparison
            let supported = configuration_reading_extract(node) != Extracted::Unsupported;
            // Notice unreadable comparisons and unusual numbers - Purpose: Never skip them silently
            let odd = match node { Node::Number(_) => true, Node::Text(text) => text.contains(['<', '>']) && text.chars().any(|c| c.is_ascii_digit()), _ => false };
            // Keep it when it matters - Purpose: Words and truth values are not thresholds
            if supported || odd { found.push(Candidate { pointer: pointer.clone(), supported }); }
        }
        // Other scalars - Purpose: Not marked
        _ => {}
    }
}

// Define a function called configuration_reading_candidates with a root and patterns - Purpose: List the places that look like thresholds
pub fn configuration_reading_candidates(root: &Node, patterns: &[String]) -> Vec<Candidate> {
    // Start empty - Purpose: Collect during the walk
    let mut found = Vec::new();
    // Walk from the root - Purpose: Nothing is marked yet
    configuration_reading_walk(root, &mut String::new(), false, patterns, &mut found);
    // Return the list - Purpose: In document order
    found
}
