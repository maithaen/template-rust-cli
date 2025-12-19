//! CLI argument parsing module
//!
//! This module defines the command-line interface using clap's derive macro.

use clap::{Parser, Subcommand};

/// A modern Rust CLI application template
#[derive(Parser, Debug)]
#[command(
    name = "my-cli",
    author,
    version,
    about = "A modern Rust CLI application template with rich terminal UI",
    long_about = "A production-ready Rust CLI template with structured logging, \
                  argument parsing, rich terminal UI, and modular architecture."
)]
pub struct Args {
    /// Increase verbosity level (can be used multiple times: -v, -vv, -vvv)
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    pub verbose: u8,

    /// Suppress all output except errors
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Optional name to greet
    #[arg(short, long)]
    pub name: Option<String>,

    /// Subcommand to run
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// Available subcommands
#[derive(Subcommand, Debug, Clone)]
pub enum Command {
    /// Run the TUI demo (full terminal user interface)
    #[command(name = "tui")]
    Tui,

    /// Run the progress bar demo
    #[command(name = "progress")]
    Progress,

    /// Run the interactive prompts demo
    #[command(name = "prompts")]
    Prompts,

    /// Run the styled text demo
    #[command(name = "style")]
    Style,

    /// Run all UI demos
    #[command(name = "demo")]
    Demo,
}

impl Args {
    /// Parse command-line arguments
    pub fn parse_args() -> Self {
        Self::parse()
    }

    /// Get the effective log level based on verbose and quiet flags
    pub fn log_level(&self) -> log::LevelFilter {
        if self.quiet {
            return log::LevelFilter::Error;
        }

        match self.verbose {
            0 => log::LevelFilter::Info,
            1 => log::LevelFilter::Debug,
            _ => log::LevelFilter::Trace,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_log_level() {
        let args = Args {
            verbose: 0,
            quiet: false,
            name: None,
            command: None,
        };
        assert_eq!(args.log_level(), log::LevelFilter::Info);
    }

    #[test]
    fn test_verbose_log_level() {
        let args = Args {
            verbose: 1,
            quiet: false,
            name: None,
            command: None,
        };
        assert_eq!(args.log_level(), log::LevelFilter::Debug);
    }

    #[test]
    fn test_very_verbose_log_level() {
        let args = Args {
            verbose: 2,
            quiet: false,
            name: None,
            command: None,
        };
        assert_eq!(args.log_level(), log::LevelFilter::Trace);
    }

    #[test]
    fn test_quiet_overrides_verbose() {
        let args = Args {
            verbose: 2,
            quiet: true,
            name: None,
            command: None,
        };
        assert_eq!(args.log_level(), log::LevelFilter::Error);
    }
}
