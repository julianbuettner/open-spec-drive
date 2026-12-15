//! The `spec` command. It runs from the repository root and reads
//! `specs/config.toml`.

mod commands;
mod repository;

use std::path::Path;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use commands::Outcome;

#[derive(Parser)]
#[command(
    name = "spec",
    version,
    about = "Validate specs and map tests and lint rules to them"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check the format of all specs.
    Validate {
        /// Allow the placeholders `NEW-<n>` and `[OPEN: …]`, while specs are written.
        #[arg(long)]
        allow_placeholders: bool,
    },
    /// Check the tests and lint rules named after specs, and coverage.
    Check,
    /// List the tests and lint rules of a spec.
    Tests {
        /// A spec ID such as `FORMAT-012`.
        id: String,
    },
}

fn main() -> ExitCode {
    let root = Path::new(".");
    let result = match Cli::parse().command {
        Command::Validate { allow_placeholders } => commands::validate(root, allow_placeholders),
        Command::Check => commands::check(root),
        Command::Tests { id } => commands::tests(root, &id),
    };
    match result {
        Ok(Outcome::Passed) => ExitCode::SUCCESS,
        Ok(Outcome::Failed) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::from(2)
        }
    }
}
