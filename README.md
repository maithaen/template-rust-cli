# 🦀 My CLI - Rust CLI Template

A modern, production-ready Rust CLI application template with **rich terminal UI** (similar to Python's Rich or Go's Bubble Tea), structured logging, argument parsing, and modular architecture.

## ✨ Features

- **🎨 Rich Terminal UI** - Styled text, colors, emojis, panels, and more
- **📊 Progress Bars & Spinners** - Using [indicatif](https://docs.rs/indicatif)
- **🎯 Interactive Prompts** - Using [dialoguer](https://docs.rs/dialoguer)
- **📺 Full TUI Framework** - Using [ratatui](https://docs.rs/ratatui)
- **🔧 Argument Parsing** - Using [clap](https://docs.rs/clap) with derive macros
- **📝 Structured Logging** - Using [log](https://docs.rs/log) and [env_logger](https://docs.rs/env_logger)
- **🧪 Testing** - Unit tests and integration tests with [assert_cmd](https://docs.rs/assert_cmd)
- **📦 Modular Architecture** - Clean separation of concerns
- **🚀 Optimized Release Builds** - LTO, stripped binaries, and panic=abort
- **🌍 Cross-Platform** - Works on Windows, macOS, and Linux

## 📋 Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (1.70.0 or later)
- Cargo (comes with Rust)

## 🚀 Quick Start

### Option 1: One-Line Setup (Recommended)

Create a new project with a custom name using our setup scripts:

**Linux/macOS:**
```bash
curl -sSL https://raw.githubusercontent.com/maithaen/template-rust-cli/main/setup.sh | bash -s -- my-awesome-cli
```

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/maithaen/template-rust-cli/main/setup.ps1 -OutFile setup.ps1; .\setup.ps1 -Name "my-awesome-cli"
```

### Option 2: Manual Clone

```bash
# Clone the repository
git clone https://github.com/maithaen/template-rust-cli.git my-project
cd my-project

# Run setup script locally
./setup.sh my-awesome-cli        # Linux/macOS
.\setup.ps1 -Name "my-awesome-cli"  # Windows
```

### Setup Script Options

**Bash (Linux/macOS):**
```bash
./setup.sh <project-name> [options]

Options:
  --author <name>   Your name for the author field
  --github <user>   Your GitHub username
  --path <dir>      Directory to create project in (default: .)
  --no-git          Skip git initialization
  --help            Show help message

# Example with all options:
./setup.sh my-cli --author "John Doe" --github johndoe --path ~/projects
```

**PowerShell (Windows):**
```powershell
.\setup.ps1 -Name <project-name> [options]

Options:
  -Name <string>    Project name (required)
  -Author <string>  Your name for the author field
  -GitHub <string>  Your GitHub username
  -Path <string>    Directory to create project in (default: .)
  -NoGit            Skip git initialization

# Example with all options:
.\setup.ps1 -Name "my-cli" -Author "John Doe" -GitHub "johndoe" -Path "C:\projects"
```

### Build and Run

```bash
cd my-awesome-cli

# Build
cargo build

# Run
cargo run -- --help
cargo run -- demo
```

## 🎮 CLI Usage

```
A modern Rust CLI application template with rich terminal UI

Usage: my-cli [OPTIONS] [COMMAND]

Commands:
  tui       Run the TUI demo (full terminal user interface)
  progress  Run the progress bar demo
  prompts   Run the interactive prompts demo
  style     Run the styled text demo
  demo      Run all UI demos
  help      Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose...   Increase verbosity level (-v, -vv, -vvv)
  -q, --quiet        Suppress all output except errors
  -n, --name <NAME>  Optional name to greet
  -h, --help         Print help
  -V, --version      Print version
```

## 🎨 UI Components

### Styled Text (`cargo run -- style`)

Rich text output with colors, emojis, panels, and formatted layouts:

```rust
use my_cli::ui::style;

// Messages
println!("{}", style::success("Operation completed!"));
println!("{}", style::error("Something went wrong"));
println!("{}", style::warning("Proceed with caution"));
println!("{}", style::info("Information message"));

// Panels and sections
style::print_header("My Application");
style::print_section("Configuration");
style::print_kv("Version", "1.0.0");
style::print_bullet("Feature enabled");
style::print_numbered(1, "First step");
```

### Progress Bars & Spinners (`cargo run -- progress`)

```rust
use my_cli::ui::progress;
use std::time::Duration;
use std::thread;

// Create a spinner
let spinner = progress::create_spinner("Loading...");
thread::sleep(Duration::from_secs(2));
spinner.finish_with_message("Done!");

// Create a progress bar
let pb = progress::create_progress_bar(100, "Processing");
for i in 0..100 {
    thread::sleep(Duration::from_millis(20));
    pb.inc(1);
}
pb.finish_with_message("Complete!");

// Task runner
let runner = progress::TaskRunner::new();
let result = runner.run_task("Compiling...", || {
    thread::sleep(Duration::from_secs(1));
    42
});
```

### Interactive Prompts (`cargo run -- prompts`)

```rust
use my_cli::ui::prompt;

// Text input
let name: String = prompt::input("What's your name?")?;

// Confirmation
let confirmed = prompt::confirm("Continue?")?;

// Selection
let options = vec!["Option A", "Option B", "Option C"];
let choice = prompt::select("Choose one:", &options)?;

// Multi-selection
let selected = prompt::multi_select("Select features:", &options)?;

// Password
let password = prompt::password("Enter password:")?;

// Menu
use my_cli::ui::prompt::{Menu, MenuItem};
let menu = Menu::new("Main Menu")
    .add_item(MenuItem::with_description("New", "Create new project"))
    .add_item(MenuItem::with_description("Open", "Open existing"))
    .add("Exit");
let choice = menu.show()?;
```

### Full TUI (`cargo run -- tui`)

```rust
use my_cli::ui::tui::{App, run_app};
use crossterm::event::KeyCode;
use ratatui::Frame;

// Implement the App trait for your application
struct MyApp { /* ... */ }

impl App for MyApp {
    fn handle_input(&mut self, key: KeyCode) -> bool {
        match key {
            KeyCode::Char('q') => false, // Exit
            _ => true, // Continue
        }
    }

    fn render(&self, frame: &mut Frame) {
        // Render your UI using ratatui widgets
    }

    fn title(&self) -> &str {
        "My Application"
    }
}

// Run the app
let mut app = MyApp::new();
run_app(&mut app)?;
```

## 🧪 Testing

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_help_flag

# Run only unit tests
cargo test --lib

# Run only integration tests
cargo test --test integration_test
```

## 🔧 Makefile Commands

The project includes a comprehensive Makefile for common tasks:

```bash
# Build
make build          # Debug build
make release        # Release build (optimized)

# Run
make run            # Run in debug mode
make demo           # Run all UI demos
make tui            # Run TUI demo
make style          # Run style demo
make progress       # Run progress demo
make prompts        # Run prompts demo

# Testing
make test           # Run all tests
make test-verbose   # Run tests with output
make test-lib       # Run only library tests

# Code Quality
make fmt            # Format code
make lint           # Run clippy linter
make check          # Check for errors

# Documentation
make doc            # Generate docs
make doc-open       # Generate and open docs

# Installation
make install        # Install to ~/.cargo/bin
make uninstall      # Uninstall

# Development
make dev            # Full dev cycle (fmt, lint, test, build)
make ci             # CI pipeline (fmt-check, lint, test)
make clean          # Clean build artifacts

# Cross-compilation
make build-linux    # Build for Linux
make build-windows  # Build for Windows
make build-macos    # Build for macOS
make build-all      # Build for all platforms

# Info
make help           # Show all commands
make version        # Show version
make info           # Show project info
make deps           # Show dependency tree
```

## 📁 Project Structure

```
template-rust-cli/
├── Cargo.toml              # Project manifest and dependencies
├── Makefile                # Build automation
├── setup.sh                # Setup script (Linux/macOS)
├── setup.ps1               # Setup script (Windows)
├── README.md               # This file
├── LICENSE                 # MIT License
├── .gitignore              # Git ignore rules
├── docs/
│   └── EXAMPLE.md          # Step-by-step tutorial
├── src/
│   ├── main.rs             # Application entry point
│   ├── lib.rs              # Library crate with core logic
│   ├── cli.rs              # CLI argument definitions
│   └── ui/                 # Terminal UI module
│       ├── mod.rs          # UI module exports
│       ├── style.rs        # Styled text & colors
│       ├── progress.rs     # Progress bars & spinners
│       ├── prompt.rs       # Interactive prompts
│       └── tui.rs          # Full TUI framework
└── tests/
    └── integration_test.rs # Integration tests
```

## 🛠️ Customization

### Rename the Project

1. Update `name` in `Cargo.toml`
2. Update the binary name in `[[bin]]` section
3. Update references in `src/main.rs` (the `use` statement)
4. Update test references in `tests/integration_test.rs`

> 💡 **Tip:** Use the setup scripts (`setup.sh` or `setup.ps1`) to automatically rename the project!

### Add New Commands

📖 **See [docs/EXAMPLE.md](docs/EXAMPLE.md) for a complete step-by-step tutorial!**

Quick example - add a `--greet` flag:

**1. Update `src/cli.rs`:**
```rust
pub struct Args {
    // ... existing fields ...

    /// Greet someone with a friendly message
    #[arg(short, long)]
    pub greet: Option<String>,
}
```

**2. Update `src/main.rs`:**
```rust
// Handle --greet flag
if let Some(name) = &args.greet {
    println!("👋 Hi {}, how are you today?", name);
    return ExitCode::SUCCESS;
}
```

**3. Test it:**
```bash
cargo run -- --greet john
# Output: 👋 Hi john, how are you today?
```

### Add Subcommands

Add to the `Command` enum in `src/cli.rs`:

```rust
#[derive(Subcommand, Debug, Clone)]
pub enum Command {
    // ... existing commands ...

    /// Your new command
    #[command(name = "mycommand")]
    MyCommand {
        #[arg(short, long)]
        flag: bool,
    },
}
```

Then handle it in `main.rs`:

```rust
Command::MyCommand { flag } => {
    // Your logic here
}
```


## 📦 Building for Release

```bash
# Build optimized binary
cargo build --release

# The binary will be at:
# - Linux/macOS: target/release/my-cli
# - Windows: target/release/my-cli.exe
```

### Cross-Compilation

```bash
# Install cross-compilation targets
rustup target add x86_64-unknown-linux-gnu
rustup target add x86_64-pc-windows-msvc
rustup target add x86_64-apple-darwin

# Build for specific target
cargo build --release --target x86_64-unknown-linux-gnu
```

## 📚 Dependencies

| Crate | Purpose |
|-------|---------|
| `clap` | Command-line argument parsing |
| `log` + `env_logger` | Structured logging |
| `indicatif` | Progress bars & spinners |
| `console` | Styled text & colors |
| `dialoguer` | Interactive prompts |
| `ratatui` | Full TUI framework |
| `crossterm` | Cross-platform terminal control |

## 🤝 Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- [clap](https://github.com/clap-rs/clap) - Command Line Argument Parser
- [ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI Framework
- [indicatif](https://github.com/console-rs/indicatif) - Progress Bars
- [dialoguer](https://github.com/console-rs/dialoguer) - Interactive Prompts
- [console](https://github.com/console-rs/console) - Terminal Styling

---

Made with ❤️ using Rust 🦀
