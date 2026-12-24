// Import the register types - Purpose: History comes from the register
use crate::register_document::{Entry, Register};

// Define a function called history_listing_run with the register and a metric - Purpose: Choose the entries of one metric in name order
pub fn history_listing_run<'a>(register: &'a Register, metric_name: &str) -> Vec<&'a Entry> {
    // Choose the entries - Purpose: Same metric only
    let mut chosen: Vec<&Entry> = register.entries.iter().filter(|entry| entry.metric_name == metric_name).collect();
    // Sort by name - Purpose: Previous values keep their file order inside each entry
    chosen.sort_by(|left, right| left.threshold_name.cmp(&right.threshold_name));
    // Return them - Purpose: An empty list means the metric is not registered
    chosen
}
