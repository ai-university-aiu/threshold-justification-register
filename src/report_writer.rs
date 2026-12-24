// Import the check report - Purpose: One of the three reports
use crate::check_evaluation::{CheckReport, Finding};
// Import the error names - Purpose: Error responses
use crate::error_model::{error_model_name, Failure};
// Import the register types - Purpose: History output
use crate::register_document::{Entry, PreviousValue};
// Import the status items - Purpose: Render output
use crate::status_rendering::StatusItem;
// Import the JSON builder - Purpose: Sorted keys give identical bytes
use serde_json::{json, Value};

// Define a function called report_writer_json with a value - Purpose: One JSON layout with no time stamp
pub fn report_writer_json(value: &Value) -> String {
    // Print with indentation - Purpose: Readable and stable
    format!("{value:#}\n")
}

// Define a function called report_writer_clean with a text - Purpose: A file must not be able to disturb a terminal
pub fn report_writer_clean(text: &str) -> String {
    // Replace control and direction characters - Purpose: Newlines included, so one fact stays on one line
    text.chars().map(|c| if c.is_control() || matches!(c, '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}') { ' ' } else { c }).collect()
}

// Define a function called report_writer_finding_value with a finding - Purpose: One finding as JSON
fn report_writer_finding_value(finding: &Finding) -> Value {
    // Build the object - Purpose: Every field always present
    json!({"finding_kind": finding.finding_kind, "threshold_name": finding.threshold_name, "file_name": finding.file_name, "pointer": finding.pointer, "register_value": finding.register_value, "file_value": finding.file_value})
}

// Define a function called report_writer_check_json with the report - Purpose: The check command as JSON
pub fn report_writer_check_json(report: &CheckReport) -> Value {
    // Convert the findings - Purpose: Already sorted
    let findings: Vec<Value> = report.findings.iter().map(report_writer_finding_value).collect();
    // Build the object - Purpose: Matches the published schema
    json!({"schema_version": "1", "command": "check", "today": report.today.to_string(), "register_only": report.register_only, "entries_checked": report.entries_checked, "bindings_checked": report.bindings_checked, "bindings_not_checked": report.bindings_not_checked, "files_supplied": report.files_supplied, "discovery_key_patterns": report.discovery_key_patterns, "findings": findings})
}

// Define a function called report_writer_check_text with the report - Purpose: The check command for people
pub fn report_writer_check_text(report: &CheckReport) -> String {
    // Start with the counts - Purpose: An empty check must be visible
    let mut out = format!("checked {} entries and {} bindings against {} files on {}; {} bindings not checked\n", report.entries_checked, report.bindings_checked, report.files_supplied, report.today, report.bindings_not_checked);
    // Add each finding - Purpose: One line each
    for finding in &report.findings {
        // Join the parts that exist - Purpose: Keep lines short
        let mut line = finding.finding_kind.to_string();
        // Add each present part - Purpose: Label and value
        for (label, value) in [("threshold", Some(&finding.threshold_name)), ("file", Some(&finding.file_name)), ("pointer", Some(&finding.pointer)), ("register_value", finding.register_value.as_ref()), ("file_value", finding.file_value.as_ref())] {
            // Skip empty parts - Purpose: Nothing to say
            if let Some(value) = value.filter(|value| !value.is_empty()) { line.push_str(&format!(" {label}={}", report_writer_clean(value))); }
        }
        // Keep the line - Purpose: Next finding
        out.push_str(&format!("{line}\n"));
    }
    // Close with the count - Purpose: A clean run says so
    out.push_str(&format!("findings: {}\n", report.findings.len()));
    // Return the text - Purpose: Ready to write
    out
}

// Define a function called report_writer_render_json with the items - Purpose: The render command as JSON
pub fn report_writer_render_json(items: &[StatusItem]) -> Value {
    // Convert each item - Purpose: Every field always present
    let statuses: Vec<Value> = items.iter().map(|item| json!({"metric_name": item.metric_name, "status": item.status, "reason": item.reason, "value": item.value, "held_thresholds": item.held_thresholds})).collect();
    // Build the object - Purpose: Matches the published schema
    json!({"schema_version": "1", "command": "render", "statuses": statuses})
}

// Define a function called report_writer_render_text with the items - Purpose: The render command for people
pub fn report_writer_render_text(items: &[StatusItem]) -> String {
    // Print one line per metric - Purpose: Name, word and value
    let line = |item: &StatusItem| format!("{}: {} value={} {}{}\n", item.metric_name, item.status, item.value.as_deref().unwrap_or("none"), item.reason.map(str::to_string).unwrap_or_else(|| "held=".to_string()), item.held_thresholds.join(","));
    // Join the lines - Purpose: Already sorted
    let body: String = items.iter().map(line).collect();
    // Say when there is nothing - Purpose: Never an empty answer
    if body.is_empty() { "no metrics\n".to_string() } else { body }
}

// Define a function called report_writer_previous_value with one earlier value - Purpose: History as JSON
fn report_writer_previous_value(previous: &PreviousValue) -> Value {
    // Build the object - Purpose: Every field
    json!({"value": previous.value.to_string(), "reason": previous.reason, "owner": previous.owner, "evidence_reference": previous.evidence_reference, "replaced_on": previous.replaced_on.to_string()})
}

// Define a function called report_writer_history_json with a metric and its entries - Purpose: The history command as JSON
pub fn report_writer_history_json(metric_name: &str, entries: &[&Entry]) -> Value {
    // Convert each entry - Purpose: Current value and earlier ones
    let entry = |entry: &&Entry| json!({"threshold_name": entry.threshold_name, "comparison": entry.comparison.comparison_name(), "level": entry.level.level_name(), "value": entry.value.to_string(), "reason": entry.reason, "owner": entry.owner, "evidence_reference": entry.evidence_reference, "review_by": entry.review_by.map(|date| date.to_string()), "previous_values": entry.previous_values.iter().map(report_writer_previous_value).collect::<Vec<_>>()});
    // Build the object - Purpose: An unknown metric has no entries and a finding word
    json!({"schema_version": "1", "command": "history", "metric_name": metric_name, "finding_kind": entries.is_empty().then_some("unregistered_metric"), "entries": entries.iter().map(entry).collect::<Vec<_>>()})
}

// Define a function called report_writer_history_text with a metric and its entries - Purpose: The history command for people
pub fn report_writer_history_text(metric_name: &str, entries: &[&Entry]) -> String {
    // Say when the metric is unknown - Purpose: Never an empty answer
    if entries.is_empty() { return format!("unregistered_metric: {}\n", report_writer_clean(metric_name)); }
    // Show an absent fact plainly - Purpose: Gaps must be visible
    let show = |fact: &Option<String>| report_writer_clean(fact.as_deref().unwrap_or("MISSING"));
    // Start empty - Purpose: Collect blocks
    let mut out = String::new();
    // Print each entry - Purpose: Current value first
    for entry in entries {
        // Print the rule - Purpose: Name, comparison, value and level
        out.push_str(&format!("{}: {} {} {} gives {}\n", entry.threshold_name, entry.metric_name, entry.comparison.comparison_name(), entry.value, entry.level.level_name()));
        // Print the facts - Purpose: Reason, owner, evidence, date
        out.push_str(&format!("  reason: {}\n  owner: {}\n  evidence_reference: {}\n  review_by: {}\n", show(&entry.reason), show(&entry.owner), show(&entry.evidence_reference), entry.review_by.map_or("MISSING".to_string(), |date| date.to_string())));
        // Print earlier values - Purpose: Oldest first
        for previous in &entry.previous_values {
            // Print one earlier value - Purpose: With why and who
            out.push_str(&format!("  earlier {} until {}: {} (owner: {}; evidence_reference: {})\n", previous.value, previous.replaced_on, report_writer_clean(&previous.reason), report_writer_clean(&previous.owner), report_writer_clean(&previous.evidence_reference)));
        }
    }
    // Return the text - Purpose: Ready to write
    out
}

// Define a function called report_writer_error_json with a failure - Purpose: Errors in the machine form
pub fn report_writer_error_json(failure: &Failure) -> String {
    // Build the object - Purpose: Matches the published schema
    report_writer_json(&json!({"schema_version": "1", "error_code": error_model_name(failure.kind), "message": failure.message}))
}
