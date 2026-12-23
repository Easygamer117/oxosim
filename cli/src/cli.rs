use std::path::PathBuf;

use clap::builder::Styles;
use clap::{Args, Parser, Subcommand};

use crate::shell::{HEADER, LITERAL, PLACEHOLDER};

const STYLES: Styles = Styles::styled()
    .header(HEADER)
    .usage(HEADER)
    .literal(LITERAL)
    .placeholder(PLACEHOLDER);

/// A simulator for the Oxocard with its 8x8 LED matrix
#[derive(Debug, Parser)]
#[command(name = "oxosim", version, styles = STYLES)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create a new project
    New {
        /// Directory to create
        path: PathBuf,
    },
    /// Create a project in an existing directory
    Init {
        /// Directory to initialize
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Check types and report errors, but don't run the program
    #[command(visible_alias = "c")]
    Check(TargetArgs),
    /// Check and run a program in the simulator
    #[command(visible_alias = "r")]
    Run(RunArgs),
}

#[derive(Debug, Args)]
pub struct TargetArgs {
    /// Python file or project directory [default: project in the current directory]
    pub path: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct RunArgs {
    #[command(flatten)]
    pub target: TargetArgs,

    /// Run the program even if it has type errors
    #[arg(long)]
    pub no_check: bool,

    /// Only print the output of the program, without showing the device
    #[arg(long)]
    pub headless: bool,
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    #[test]
    fn definition_is_valid() {
        super::Cli::command().debug_assert();
    }
}
