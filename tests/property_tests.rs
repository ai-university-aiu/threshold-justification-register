// Import the shared helpers - Purpose: Run whole commands
mod common;
// Import the helpers - Purpose: Short names
use common::{memory, run};
// Import the property tools - Purpose: Try many generated inputs
use proptest::prelude::*;
// Import the parts under test - Purpose: Numbers, dates and parsers
use threshold_justification_register::{calendar_date::calendar_date_parse, decimal_number::decimal_number_parse, strict_document_reading::strict_document_reading_parse_yaml, strict_json_reading::strict_json_reading_parse};

// Define the properties - Purpose: Laws that hold for every input
proptest! {
    // Mark as a test - Purpose: Equal spellings
    #[test]
    // Define the property - Purpose: Two decimal texts for one number compare equal
    fn test_spellings_of_one_number_are_equal(whole in 0u64..1_000_000, places in 0usize..6, zeros in 0usize..5) {
        // Write the number plainly - Purpose: A scaled integer
        let plain = format!("{whole}e-{places}");
        // Write it with padding zeros - Purpose: Same value
        let padded = format!("{whole}{}e-{}", "0".repeat(zeros), places + zeros);
        // Compare - Purpose: Equal, and equal to its own printed form
        let number = decimal_number_parse(&plain).unwrap();
        // Check the padded spelling - Purpose: Equality
        prop_assert_eq!(&number, &decimal_number_parse(&padded).unwrap());
        // Check the printed spelling - Purpose: Round trip
        prop_assert_eq!(&number, &decimal_number_parse(&number.to_string()).unwrap());
    }

    // Mark as a test - Purpose: Order
    #[test]
    // Define the property - Purpose: Decimal order agrees with integer order
    fn test_order_agrees_with_integers(left in any::<i32>(), right in any::<i32>(), places in 0u32..12) {
        // Parse both with one scale - Purpose: The scale keeps the order
        let parse = |value: i32| decimal_number_parse(&format!("{value}e-{places}")).unwrap();
        // Compare the orders - Purpose: Identical
        prop_assert_eq!(parse(left).cmp(&parse(right)), left.cmp(&right));
    }

    // Mark as a test - Purpose: Date order
    #[test]
    // Define the property - Purpose: Date order agrees with text order
    fn test_date_order_agrees_with_text_order(first in "20[0-9]{2}-(0[1-9]|1[0-2])-(0[1-9]|1[0-9]|2[0-8])", second in "20[0-9]{2}-(0[1-9]|1[0-2])-(0[1-9]|1[0-9]|2[0-8])") {
        // Compare both ways - Purpose: Same answer
        prop_assert_eq!(calendar_date_parse(&first).cmp(&calendar_date_parse(&second)), first.cmp(&second));
    }

    // Mark as a test - Purpose: Entry order
    #[test]
    // Define the property - Purpose: Reordering register entries does not change any report
    fn test_entry_order_does_not_change_reports(order in Just((0..5).collect::<Vec<u32>>()).prop_shuffle()) {
        // Write one entry - Purpose: Incomplete entries give findings
        let entry = |n: &u32| format!("{{\"threshold_name\":\"t{n}\",\"metric_name\":\"m\",\"comparison\":\"above\",\"level\":\"watch\",\"value\":{n}}}");
        // Run all three commands - Purpose: In a given order
        let reports = |places: &[u32]| {
            // Build the files - Purpose: Register and snapshot
            let storage = memory(&[("r.json", &format!("{{\"schema_version\":\"1\",\"entries\":[{}]}}", places.iter().map(entry).collect::<Vec<_>>().join(","))), ("m.json", "{\"schema_version\":\"1\",\"metrics\":{\"m\":3}}")]);
            // Collect the outputs - Purpose: Compare them
            [run(&storage, &["check", "--register", "r.json", "--today", "2026-12-23"]), run(&storage, &["render", "--register", "r.json", "--metrics", "m.json"]), run(&storage, &["history", "--register", "r.json", "--metric", "m"])]
        };
        // Compare with the sorted order - Purpose: Identical bytes
        prop_assert_eq!(reports(&order), reports(&[0, 1, 2, 3, 4]));
    }

    // Mark as a test - Purpose: Robustness
    #[test]
    // Define the property - Purpose: No text makes either parser panic
    fn test_parsers_never_panic(text in "[ -~\\n\\t\\[\\]{}&*!|>'\"%é]{0,200}") {
        // Parse as YAML - Purpose: Any outcome but a panic
        let _ = strict_document_reading_parse_yaml(&text);
        // Parse as JSON - Purpose: Any outcome but a panic
        let _ = strict_json_reading_parse(&text);
    }
}
