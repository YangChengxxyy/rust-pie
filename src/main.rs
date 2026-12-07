use std::error::Error;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use rp_core::AppPaths;

#[derive(Debug, Parser)]
#[command(
    name = "rust-pie",
    version,
    about = "Rust model gateway and agent manager",
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print the resolved configuration and cache directories.
    Paths(PathsArgs),
}

#[derive(Debug, Args)]
struct PathsArgs {
    /// Emit machine-readable JSON instead of labelled text.
    #[arg(long)]
    json: bool,
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    match cli.command {
        Command::Paths(args) => {
            let paths = AppPaths::from_env()?;
            if args.json {
                println!("{}", serde_json::to_string(&paths)?);
            } else {
                println!("configuration: {}", paths.config_dir().display());
                println!("cache: {}", paths.cache_dir().display());
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rust-pie: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_paths_command() {
        let cli =
            Cli::try_parse_from(["rust-pie", "paths", "--json"]).expect("valid paths command");

        assert!(matches!(
            cli.command,
            Command::Paths(PathsArgs { json: true })
        ));
    }

    #[test]
    fn missing_command_prints_help_instead_of_starting_a_service() {
        let error = Cli::try_parse_from(["rust-pie"])
            .expect_err("a command is required during workspace initialization");

        assert_eq!(
            error.kind(),
            clap::error::ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
    }
}
