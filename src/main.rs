//! # My CLI Application
//!
//! A modern Rust CLI application template with rich terminal UI,
//! structured logging, and argument parsing.

use log::{debug, error, info, trace};
use my_cli::{
    cli::{Args, Command},
    run,
    ui::{self, style as ui_style},
    AppConfig,
};
use std::process::ExitCode;

fn main() -> ExitCode {
    // Parse command-line arguments
    let args = Args::parse_args();

    // Initialize the logger with the appropriate level
    init_logger(args.log_level());

    trace!("Application starting");
    debug!("Parsed arguments: {:?}", args);

    // Handle subcommands
    if let Some(command) = &args.command {
        return match run_command(command) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                error!("Command error: {}", e);
                eprintln!("{}", ui_style::error(&e.to_string()));
                ExitCode::FAILURE
            }
        };
    }

    // Default: Run the main application logic
    let config = AppConfig::new(args.name.clone());

    match run(config) {
        Ok(()) => {
            info!("Application completed successfully");
            ExitCode::SUCCESS
        }
        Err(e) => {
            error!("Application error: {}", e);
            eprintln!("{}", ui_style::error(&e.to_string()));
            ExitCode::FAILURE
        }
    }
}

/// Handle subcommands
fn run_command(command: &Command) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        Command::Tui => {
            println!("{}", ui_style::info("Starting TUI demo..."));
            println!("{}", ui_style::warning("Press 'q' to exit the TUI"));
            std::thread::sleep(std::time::Duration::from_secs(1));
            ui::tui::demo_tui()?;
            println!("{}", ui_style::success("TUI demo completed!"));
        }
        Command::Progress => {
            ui_style::print_header("Progress Bar Demo");
            ui::progress::demo_progress();
            println!("{}", ui_style::success("Progress demo completed!"));
        }
        Command::Prompts => {
            ui_style::print_header("Interactive Prompts Demo");
            ui::prompt::demo_prompts()?;
            println!("{}", ui_style::success("Prompts demo completed!"));
        }
        Command::Style => {
            demo_styles();
        }
        Command::Demo => {
            // Run all demos except TUI (which takes over the screen)
            ui_style::print_header("🦀 Rust CLI Template - Full Demo");

            // Style demo
            demo_styles();
            std::thread::sleep(std::time::Duration::from_secs(1));

            // Progress demo
            ui_style::print_section("Progress Bars & Spinners");
            ui::progress::demo_progress();

            // Info about prompts and TUI
            ui_style::print_section("Other Demos");
            ui_style::print_bullet("Run 'my-cli prompts' for interactive prompts demo");
            ui_style::print_bullet("Run 'my-cli tui' for full TUI demo");

            println!();
            println!("{}", ui_style::success("Demo completed!"));
        }
    }
    Ok(())
}

/// Demo styled text output
fn demo_styles() {
    ui_style::print_header("Styled Text Demo");

    // Messages
    ui_style::print_section("Message Styles");
    println!("  {}", ui_style::success("This is a success message"));
    println!("  {}", ui_style::error("This is an error message"));
    println!("  {}", ui_style::warning("This is a warning message"));
    println!("  {}", ui_style::info("This is an info message"));

    // Panel
    ui_style::print_panel(
        "Features",
        &[
            "✨ Styled text with colors and emojis",
            "📊 Progress bars and spinners",
            "🎯 Interactive prompts",
            "📺 Full TUI framework",
        ],
    );

    // Key-value pairs
    ui_style::print_section("Configuration");
    ui_style::print_kv("Version", "0.1.0");
    ui_style::print_kv("Author", "maithaen");
    ui_style::print_kv("License", "MIT");

    // Numbered list
    ui_style::print_section("Quick Start");
    ui_style::print_numbered(1, "Clone the repository");
    ui_style::print_numbered(2, "Run 'cargo build'");
    ui_style::print_numbered(3, "Execute 'cargo run -- demo'");

    // Bullet list
    ui_style::print_section("Available Commands");
    ui_style::print_bullet("tui - Full terminal UI demo");
    ui_style::print_bullet("progress - Progress bars demo");
    ui_style::print_bullet("prompts - Interactive prompts demo");
    ui_style::print_bullet("style - This styled text demo");
    ui_style::print_bullet("demo - Run all demos");

    println!();
}

/// Initialize the env_logger with custom formatting
fn init_logger(level: log::LevelFilter) {
    env_logger::Builder::new()
        .filter_level(level)
        .format_timestamp_secs()
        .format_module_path(false)
        .init();
}
