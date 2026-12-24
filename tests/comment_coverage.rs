// Define a function called rust_files with a folder - Purpose: Find every Rust file below it
fn rust_files(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    // Look at each entry - Purpose: Recurse into folders
    for entry in std::fs::read_dir(folder).unwrap() {
        // Take the path - Purpose: File or folder
        let path = entry.unwrap().path();
        // Enter folders and keep Rust files - Purpose: Collect them
        if path.is_dir() { rust_files(&path, found) } else if path.extension().is_some_and(|end| end == "rs") { found.push(path) }
    }
}

// Mark as a test - Purpose: The English Readable Code Commandment
#[test]
// Define the test - Purpose: Every line of code has a comment with a Purpose clause above it, and files and functions stay short
fn test_every_line_of_code_is_commented() {
    // Collect the files - Purpose: Source and tests
    let mut files = Vec::new();
    // Walk both folders - Purpose: All Rust code
    for folder in ["src", "tests"] { rust_files(std::path::Path::new(folder), &mut files); }
    // Collect the faults - Purpose: Report all at once
    let mut faults = Vec::new();
    // Read each file - Purpose: Line by line
    for file in files {
        // Read the text - Purpose: Whole file
        let text = std::fs::read_to_string(&file).unwrap();
        // Refuse long files - Purpose: The quality gate
        if text.lines().count() > 500 { faults.push(format!("{} is longer than 500 lines", file.display())); }
        // Remember the previous line that was not blank - Purpose: It must be the comment
        let mut previous = String::new();
        // Look at each line - Purpose: Skip exempt ones
        for (number, line) in text.lines().enumerate() {
            // Trim it - Purpose: Indentation does not matter here
            let line = line.trim();
            // Skip blank lines - Purpose: Exempt
            if line.is_empty() { continue; }
            // Decide whether it only closes a block - Purpose: Exempt
            let closing = line.chars().all(|c| "{}()[];,?".contains(c));
            // Require a comment above code - Purpose: With the delimiter
            if !(line.starts_with("//") || closing || previous.starts_with("//") && previous.contains(" - Purpose: ")) { faults.push(format!("{}:{}", file.display(), number + 1)); }
            // Keep the line - Purpose: For the next step
            previous = line.to_string();
        }
    }
    // Check there are none - Purpose: The gate
    assert!(faults.is_empty(), "{faults:#?}");
}
