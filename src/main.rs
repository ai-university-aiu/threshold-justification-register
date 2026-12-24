// Import the library entry - Purpose: The program only wires the library to the process
use threshold_justification_register::command_line::command_line_run;

// Build this version only with cloud storage - Purpose: The default build has no cloud code
#[cfg(feature = "cloud_storage")]
// Define a function called main_run with the arguments - Purpose: Serve every location form and return the exit code
fn main_run(arguments: &[String]) -> u8 {
    // Import the adapter pieces - Purpose: Only this build needs them
    use threshold_justification_register::cloud_storage::{CloudStorage, EnvironmentStoreFactory};
    // Create the adapter - Purpose: It uses the standard credential search of each platform
    let storage = match CloudStorage::cloud_storage_new(Box::new(EnvironmentStoreFactory)) {
        // Use the adapter - Purpose: Normal case
        Ok(found) => found,
        // Stop on failure - Purpose: Report the short message
        Err(failure) => { eprintln!("threshold_justification_register: {}", failure.message); return 4; }
    };
    // Run the command - Purpose: The same library call as the default build
    command_line_run(arguments, &storage, &mut std::io::stdout(), &mut std::io::stderr())
}

// Build this version only without cloud storage - Purpose: The local path needs no account
#[cfg(not(feature = "cloud_storage"))]
// Define a function called main_run with the arguments - Purpose: Serve local paths and return the exit code
fn main_run(arguments: &[String]) -> u8 {
    // Run the command - Purpose: Only the local adapter is used
    command_line_run(arguments, &threshold_justification_register::storage_adapter::LocalStorage, &mut std::io::stdout(), &mut std::io::stderr())
}

// Define the program entry - Purpose: Turn any unexpected failure into exit code four
fn main() -> std::process::ExitCode {
    // Replace the panic printer - Purpose: No stack trace reaches the user
    std::panic::set_hook(Box::new(|_| eprintln!("threshold_justification_register: internal error")));
    // Collect the arguments lossily - Purpose: A name that is not text must not crash the program
    let arguments: Vec<String> = std::env::args_os().map(|item| item.to_string_lossy().into_owned()).collect();
    // Run and catch panics - Purpose: An internal error has its own exit code
    let code = std::panic::catch_unwind(|| main_run(&arguments)).unwrap_or(4);
    // Return the code - Purpose: The build reads it
    std::process::ExitCode::from(code)
}
