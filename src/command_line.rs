// Import the date reader - Purpose: Today is an argument
use crate::calendar_date::calendar_date_parse;
// Import the check rules - Purpose: The check command
use crate::check_evaluation::{check_evaluation_load, check_evaluation_run};
// Import the error helpers - Purpose: Failures and exit codes
use crate::error_model::{error_model_exit_code, error_model_failure, ErrorKind, Outcome};
// Import the history view - Purpose: The history command
use crate::history_listing::history_listing_run;
// Import location parsing - Purpose: Protect input files from --out
use crate::location::{location_parse, LocationPlatform};
// Import the register loader - Purpose: Every command reads it
use crate::register_document::register_document_load;
// Import the writers - Purpose: Text and JSON
use crate::report_writer::*;
// Import the status rules - Purpose: The render command
use crate::status_rendering::{status_rendering_load, status_rendering_needs_attention, status_rendering_run};
// Import the storage door - Purpose: All files go through it
use crate::storage_adapter::StorageAdapter;
// Import the argument parser - Purpose: Standard help and errors
use clap::{Args, Parser, Subcommand, ValueEnum};
// Import the writer trait - Purpose: Output streams are passed in
use std::io::Write;

// Derive the parser - Purpose: Read the whole command line
#[derive(Parser)]
// Name the program - Purpose: Help and version text
#[command(name = "threshold_justification_register", version, about = "Keeps thresholds with their reasons and checks them.")]
// Define the structure Arguments - Purpose: One subcommand
struct Arguments {
    // The subcommand - Purpose: check, render or history
    #[command(subcommand)]
    // Declare the field - Purpose: Hold the choice
    command: Command,
}

// Derive the value list - Purpose: Two output forms
#[derive(Clone, Copy, PartialEq, ValueEnum)]
// Define the enumeration OutputFormat - Purpose: text or json
enum OutputFormat {
    // Plain text - Purpose: For people
    Text,
    // JSON - Purpose: For programs
    Json,
}

// Derive the shared options - Purpose: Every command takes them
#[derive(Args)]
// Define the structure Shared - Purpose: Register and output
struct Shared {
    // The register location - Purpose: Required
    #[arg(long)]
    // Declare the field - Purpose: Local path or cloud address
    register: String,
    // The output form - Purpose: Default text
    #[arg(long = "output_format", value_enum, default_value = "text")]
    // Declare the field - Purpose: Hold the form
    output_format: OutputFormat,
    // Where to write - Purpose: Default standard output
    #[arg(long)]
    // Declare the field - Purpose: Hold the location
    out: Option<String>,
}

// Derive the subcommands - Purpose: The three commands
#[derive(Subcommand)]
// Define the enumeration Command - Purpose: Each with its own options
enum Command {
    // Compare the register with files - Purpose: check
    #[command(name = "check", about = "Compare the register with configuration files.")]
    // Declare the variant - Purpose: Its options
    Check {
        // Shared options - Purpose: Register and output
        #[command(flatten)]
        // Declare the field - Purpose: Hold them
        shared: Shared,
        // The date - Purpose: The clock is never read
        #[arg(long)]
        // Declare the field - Purpose: Year-month-day
        today: String,
        // The files - Purpose: Zero or more
        #[arg(long, num_args = 1..)]
        // Declare the field - Purpose: Locations
        configuration: Vec<String>,
        // Skip bindings - Purpose: Check completeness and dates alone
        #[arg(long = "register_only", conflicts_with = "configuration")]
        // Declare the field - Purpose: A switch
        register_only: bool,
    },
    // Judge measured values - Purpose: render
    #[command(name = "render", about = "Turn measured values into status words.")]
    // Declare the variant - Purpose: Its options
    Render {
        // Shared options - Purpose: Register and output
        #[command(flatten)]
        // Declare the field - Purpose: Hold them
        shared: Shared,
        // The snapshot - Purpose: Measured values
        #[arg(long)]
        // Declare the field - Purpose: Location
        metrics: String,
    },
    // Show earlier values - Purpose: history
    #[command(name = "history", about = "Show the current and earlier values of one metric.")]
    // Declare the variant - Purpose: Its options
    History {
        // Shared options - Purpose: Register and output
        #[command(flatten)]
        // Declare the field - Purpose: Hold them
        shared: Shared,
        // The metric - Purpose: Which history
        #[arg(long)]
        // Declare the field - Purpose: Name
        metric: String,
    },
}

// Define a function called command_line_same_place with two locations - Purpose: Recognize one file written two ways
fn command_line_same_place(left: &str, right: &str) -> bool {
    // Compare the text - Purpose: Covers cloud addresses
    if left.trim_end_matches('/') == right.trim_end_matches('/') { return true; }
    // Only local paths can differ in writing - Purpose: Cloud addresses end here
    let local = |text: &str| location_parse(text).is_ok_and(|parsed| parsed.platform == LocationPlatform::Local);
    // Compare the real paths - Purpose: ./a and a are one file
    local(left) && local(right) && matches!((std::fs::canonicalize(left), std::fs::canonicalize(right)), (Ok(first), Ok(second)) if first == second)
}

// Define a function called command_line_protect with the output and inputs - Purpose: The tool never edits a file that it reads
fn command_line_protect(out: &Option<String>, inputs: &[&str]) -> Outcome<()> {
    // Refuse writing over an input - Purpose: The register is the source of truth
    if out.as_ref().is_some_and(|target| inputs.iter().any(|input| command_line_same_place(target, input))) { return Err(error_model_failure(ErrorKind::Configuration, "--out must not name a file that the command reads")); }
    // Report success - Purpose: Safe to continue
    Ok(())
}

// Define a function called command_line_choose with the form and both renderings - Purpose: Pick text or JSON
fn command_line_choose(shared: &Shared, value: serde_json::Value, text: String) -> String {
    // Choose by form - Purpose: The person decides
    if shared.output_format == OutputFormat::Json { report_writer_json(&value) } else { text }
}

// Define a function called command_line_report with a command and storage - Purpose: Produce the report text and whether it needs attention
fn command_line_report(command: &Command, storage: &dyn StorageAdapter) -> Outcome<(String, bool)> {
    // Choose by command - Purpose: Each loads what it needs
    match command {
        // The check command - Purpose: Register against files
        Command::Check { shared, today, configuration, register_only } => {
            // Read the date - Purpose: A bad date is a configuration error
            let today = calendar_date_parse(today).ok_or_else(|| error_model_failure(ErrorKind::Configuration, "--today must be a real date written as year-month-day"))?;
            // Protect the inputs - Purpose: Before anything is read
            command_line_protect(&shared.out, &std::iter::once(&shared.register).chain(configuration).map(String::as_str).collect::<Vec<_>>())?;
            // Load the register - Purpose: Source of truth
            let register = register_document_load(storage, &shared.register)?;
            // Load the files and apply the rules - Purpose: Nothing written yet
            let report = check_evaluation_run(&register, &check_evaluation_load(storage, configuration)?, today, *register_only)?;
            // Return the text and the verdict - Purpose: Any finding fails the build
            Ok((command_line_choose(shared, report_writer_check_json(&report), report_writer_check_text(&report)), !report.findings.is_empty()))
        }
        // The render command - Purpose: Status words
        Command::Render { shared, metrics } => {
            // Protect the inputs - Purpose: Before anything is read
            command_line_protect(&shared.out, &[&shared.register, metrics])?;
            // Judge the snapshot - Purpose: Register first so its errors come first
            let items = status_rendering_run(&register_document_load(storage, &shared.register)?, &status_rendering_load(storage, metrics)?);
            // Return the text and the verdict - Purpose: Watch passes
            Ok((command_line_choose(shared, report_writer_render_json(&items), report_writer_render_text(&items)), status_rendering_needs_attention(&items)))
        }
        // The history command - Purpose: Memory of one metric
        Command::History { shared, metric } => {
            // Protect the inputs - Purpose: Before anything is read
            command_line_protect(&shared.out, &[&shared.register])?;
            // Load the register - Purpose: History lives in it
            let register = register_document_load(storage, &shared.register)?;
            // Choose the entries - Purpose: May be none
            let entries = history_listing_run(&register, metric);
            // Return the text and the verdict - Purpose: An unknown metric is a finding
            Ok((command_line_choose(shared, report_writer_history_json(metric, &entries), report_writer_history_text(metric, &entries)), entries.is_empty()))
        }
    }
}

// Define a function called command_line_deliver with the report - Purpose: Write to the chosen place
fn command_line_deliver(out: &Option<String>, text: &str, storage: &dyn StorageAdapter, standard_output: &mut dyn Write) -> Outcome<()> {
    // Write to the location when given - Purpose: Local or cloud
    if let Some(location) = out { return storage.storage_adapter_write_bytes(location, text.as_bytes()); }
    // Write to standard output - Purpose: A closed pipe is a location error, not a crash
    standard_output.write_all(text.as_bytes()).and_then(|()| standard_output.flush()).map_err(|_| error_model_failure(ErrorKind::Location, "cannot write to standard output"))
}

// Define a function called command_line_run with arguments, storage and streams - Purpose: The whole program as a testable function
pub fn command_line_run(argv: &[String], storage: &dyn StorageAdapter, standard_output: &mut dyn Write, standard_error: &mut dyn Write) -> u8 {
    // Parse the arguments - Purpose: Help goes to output, mistakes to error
    let arguments = match Arguments::try_parse_from(argv) {
        // Continue with the settings - Purpose: Normal case
        Ok(found) => found,
        // Show help or the mistake - Purpose: Help succeeds, mistakes are configuration errors
        Err(error) => {
            // Choose the stream - Purpose: Help is not an error
            let (stream, code): (&mut dyn Write, u8) = if error.use_stderr() { (standard_error, 2) } else { (standard_output, 0) };
            // Print it - Purpose: A failed write changes nothing
            let _ = write!(stream, "{}", error.render());
            // Return the code - Purpose: Zero or two
            return code;
        }
    };
    // Find the shared options - Purpose: Output form and location
    let (Command::Check { shared, .. } | Command::Render { shared, .. } | Command::History { shared, .. }) = &arguments.command;
    // Produce and deliver - Purpose: One error path for both
    let result = command_line_report(&arguments.command, storage).and_then(|(text, attention)| command_line_deliver(&shared.out, &text, storage, standard_output).map(|()| attention));
    // Turn the result into a code - Purpose: The published contract
    match result {
        // Success or finding - Purpose: Zero or one
        Ok(attention) => u8::from(attention),
        // An error - Purpose: Report it and map its kind
        Err(failure) => {
            // Choose the form - Purpose: Programs get JSON
            let text = if shared.output_format == OutputFormat::Json { report_writer_error_json(&failure) } else { format!("threshold_justification_register: {}\n", report_writer_clean(&failure.message)) };
            // Print it - Purpose: A failed write changes nothing
            let _ = standard_error.write_all(text.as_bytes());
            // Return the code - Purpose: Two, three or four
            error_model_exit_code(failure.kind)
        }
    }
}
