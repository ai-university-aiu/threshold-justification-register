// Import the error helpers - Purpose: Report bad documents
use crate::error_model::{error_model_failure, ErrorKind, Outcome};
// Import the tree types and limits - Purpose: Same shape and bounds as YAML
use crate::strict_document_reading::{strict_document_reading_limit, Document, Node, DOCUMENT_DEPTH_LIMIT, DOCUMENT_NODE_LIMIT};
// Import the set - Purpose: Refuse repeated keys
use std::collections::BTreeSet;
// Import shared pointers - Purpose: Same tree as YAML
use std::rc::Rc;

// Define the structure Reader - Purpose: A position in the text and a value count
struct Reader<'a> {
    // The whole text - Purpose: Strings are cut from it
    text: &'a str,
    // The position in bytes - Purpose: Always on a character boundary
    place: usize,
    // The values read - Purpose: Enforce the node limit
    count: usize,
}

// Implement the reader - Purpose: One small function per grammar rule
impl Reader<'_> {
    // Define a function called reader_peek - Purpose: Skip spaces and look at the next byte
    fn reader_peek(&mut self) -> Option<u8> {
        // Skip the four JSON space characters - Purpose: They carry no meaning
        while matches!(self.text.as_bytes().get(self.place), Some(b' ' | b'\t' | b'\n' | b'\r')) { self.place += 1; }
        // Return the byte - Purpose: Nothing at the end
        self.text.as_bytes().get(self.place).copied()
    }

    // Define a function called reader_fail - Purpose: Say where the syntax broke
    fn reader_fail(&self) -> crate::error_model::Failure {
        // Build the failure - Purpose: Unreadable input
        strict_document_reading_limit(&format!("JSON syntax error at byte {}", self.place))
    }

    // Define a function called reader_expect with a byte - Purpose: Require a punctuation mark
    fn reader_expect(&mut self, wanted: u8) -> Outcome<()> {
        // Fail on anything else - Purpose: Strict grammar
        if self.reader_peek() != Some(wanted) { return Err(self.reader_fail()); }
        // Step past it - Purpose: Continue
        self.place += 1;
        // Report success - Purpose: Continue
        Ok(())
    }

    // Define a function called reader_string - Purpose: Read one string, letting the JSON library decode escapes
    fn reader_string(&mut self) -> Outcome<String> {
        // Require the opening quote - Purpose: Strings start with one
        self.reader_expect(b'"')?;
        // Remember the start - Purpose: The quote is included
        let start = self.place - 1;
        // Find the closing quote - Purpose: A backslash protects the next byte
        loop {
            // Look at one byte - Purpose: End of text is an error
            match self.text.as_bytes().get(self.place) {
                // Skip an escape pair - Purpose: An escaped quote does not close
                Some(b'\\') => self.place += 2,
                // Stop at the closing quote - Purpose: The string is complete
                Some(b'"') => break,
                // Move on - Purpose: Ordinary byte
                Some(_) => self.place += 1,
                // Fail at the end - Purpose: Unclosed string
                None => return Err(self.reader_fail()),
            }
        }
        // Step past the quote - Purpose: Continue
        self.place += 1;
        // Decode the piece - Purpose: Bad escapes and control characters are refused
        self.text.get(start..self.place).and_then(|piece| serde_json::from_str(piece).ok()).ok_or_else(|| self.reader_fail())
    }

    // Define a function called reader_word - Purpose: Read a number or one of the three words
    fn reader_word(&mut self) -> Outcome<Node> {
        // Find the end of the word - Purpose: Punctuation and spaces end it
        let rest = &self.text[self.place..];
        // Cut the word - Purpose: One token
        let word = &rest[..rest.find([',', ']', '}', ' ', '\t', '\n', '\r']).unwrap_or(rest.len())];
        // Step past it - Purpose: Continue
        self.place += word.len();
        // Choose its meaning - Purpose: JSON has three words and numbers
        match word {
            // Null - Purpose: Nothing
            "null" => Ok(Node::Null),
            // True - Purpose: Truth value
            "true" => Ok(Node::Bool(true)),
            // False - Purpose: Truth value
            "false" => Ok(Node::Bool(false)),
            // A number by the JSON grammar - Purpose: Keep the written text
            _ if serde_json::from_str::<serde_json::Number>(word).is_ok() => Ok(Node::Number(word.to_string())),
            // Anything else - Purpose: Not JSON
            _ => Err(self.reader_fail()),
        }
    }

    // Define a function called reader_value with the depth - Purpose: Read one value of any shape
    fn reader_value(&mut self, depth: usize) -> Outcome<Node> {
        // Count it - Purpose: Enforce the node limit
        self.count += 1;
        // Stop past either limit - Purpose: Bound recursion and memory
        if self.count > DOCUMENT_NODE_LIMIT || depth > DOCUMENT_DEPTH_LIMIT { return Err(strict_document_reading_limit("the document is nested too deeply or holds too many values")); }
        // Choose by first byte - Purpose: The grammar is predictable
        match self.reader_peek() {
            // An object - Purpose: Pairs
            Some(b'{') => self.reader_object(depth),
            // An array - Purpose: Items
            Some(b'[') => self.reader_array(depth),
            // A string - Purpose: Text
            Some(b'"') => Ok(Node::Text(self.reader_string()?)),
            // A word or number - Purpose: The rest
            _ => self.reader_word(),
        }
    }

    // Define a function called reader_array with the depth - Purpose: Read the items of an array
    fn reader_array(&mut self, depth: usize) -> Outcome<Node> {
        // Step past the bracket - Purpose: Already seen
        self.place += 1;
        // Collect the items - Purpose: In order
        let mut items = Vec::new();
        // Handle the empty array - Purpose: No items
        if self.reader_peek() == Some(b']') { self.place += 1; return Ok(Node::List(items)); }
        // Read items until the bracket - Purpose: Commas separate them
        loop {
            // Read one item - Purpose: One level deeper
            items.push(Rc::new(self.reader_value(depth + 1)?));
            // Finish at the bracket - Purpose: End of array
            if self.reader_peek() == Some(b']') { self.place += 1; return Ok(Node::List(items)); }
            // Require a comma - Purpose: Strict grammar
            self.reader_expect(b',')?;
        }
    }

    // Define a function called reader_object with the depth - Purpose: Read the pairs of an object and refuse repeats
    fn reader_object(&mut self, depth: usize) -> Outcome<Node> {
        // Step past the brace - Purpose: Already seen
        self.place += 1;
        // Collect pairs and keys - Purpose: File order with fast repeat detection
        let (mut pairs, mut seen) = (Vec::new(), BTreeSet::new());
        // Handle the empty object - Purpose: No pairs
        if self.reader_peek() == Some(b'}') { self.place += 1; return Ok(Node::Map(pairs)); }
        // Read pairs until the brace - Purpose: Commas separate them
        loop {
            // Read the key - Purpose: Always a string
            let key = self.reader_string()?;
            // Refuse a repeated key - Purpose: One value would be silently lost
            if !seen.insert(key.clone()) { return Err(error_model_failure(ErrorKind::Schema, format!("the key {key} is repeated in one object"))); }
            // Require the colon - Purpose: Strict grammar
            self.reader_expect(b':')?;
            // Keep the pair - Purpose: One level deeper
            pairs.push((key, Rc::new(self.reader_value(depth + 1)?)));
            // Finish at the brace - Purpose: End of object
            if self.reader_peek() == Some(b'}') { self.place += 1; return Ok(Node::Map(pairs)); }
            // Require a comma - Purpose: Strict grammar
            self.reader_expect(b',')?;
        }
    }
}

// Define a function called strict_json_reading_parse with a text - Purpose: Parse one JSON document and nothing after it
pub fn strict_json_reading_parse(text: &str) -> Outcome<Document> {
    // Start the reader - Purpose: At the first byte
    let mut reader = Reader { text, place: 0, count: 0 };
    // Read the value - Purpose: The document
    let root = reader.reader_value(1)?;
    // Refuse trailing content - Purpose: Nothing may be silently ignored
    if reader.reader_peek().is_some() { return Err(reader.reader_fail()); }
    // Return the tree - Purpose: Same shape as YAML
    Ok(Document::Single(Rc::new(root)))
}
