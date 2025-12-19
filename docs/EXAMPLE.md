# 📚 Example: Adding a `--greet` Command

This step-by-step guide shows you how to add a new `--greet` command to your CLI application.

**Goal:** Add a `--greet <name>` flag that outputs: `Hi <name>, how are you today?`

```bash
# After completing this tutorial:
cargo run -- --greet john
# Output: 👋 Hi john, how are you today?
```

---

## Step 1: Update CLI Arguments (`src/cli.rs`)

Open `src/cli.rs` and add the new argument to the `Args` struct:

### Before:
```rust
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
```

### After:
```rust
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

    /// Greet someone with a friendly message
    #[arg(short, long)]
    pub greet: Option<String>,  // 👈 Add this line

    /// Subcommand to run
    #[command(subcommand)]
    pub command: Option<Command>,
}
```

### Update the tests too:

Find the test section and add the `greet` field to all test structs:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_log_level() {
        let args = Args {
            verbose: 0,
            quiet: false,
            name: None,
            greet: None,  // 👈 Add this line
            command: None,
        };
        assert_eq!(args.log_level(), log::LevelFilter::Info);
    }

    // ... update other tests similarly
}
```

---

## Step 2: Handle the New Argument (`src/main.rs`)

Open `src/main.rs` and add logic to handle the `--greet` flag.

### Find this section:
```rust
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
            // ...
        };
    }
```

### Add the greet handling before the subcommand check:

```rust
fn main() -> ExitCode {
    // Parse command-line arguments
    let args = Args::parse_args();

    // Initialize the logger with the appropriate level
    init_logger(args.log_level());

    trace!("Application starting");
    debug!("Parsed arguments: {:?}", args);

    // 👇 Add this block - Handle --greet flag
    if let Some(name) = &args.greet {
        greet_user(name);
        return ExitCode::SUCCESS;
    }

    // Handle subcommands
    if let Some(command) = &args.command {
        // ...
    }
```

### Add the greet function:

Add this function at the bottom of `main.rs` (before the `init_logger` function):

```rust
/// Greet a user with a friendly message
fn greet_user(name: &str) {
    use my_cli::ui::style;
    
    // Using styled output
    println!("{}", style::success(&format!("Hi {}, how are you today?", name)));
    
    // Or with emoji
    println!("👋 Hi {}, how are you today?", name);
    
    // Log the action
    log::info!("Greeted user: {}", name);
}
```

---

## Step 3: Add a Styled Version (Optional)

For more advanced styling, you can use the UI module:

```rust
/// Greet a user with rich styling
fn greet_user(name: &str) {
    use my_cli::ui::style::{self, SPARKLE};
    use console::style as console_style;
    
    // Create a styled greeting
    let greeting = format!("Hi {}, how are you today?", name);
    
    // Print with styling
    println!();
    style::print_panel("Greeting", &[&greeting]);
    
    // Or use console colors directly
    println!(
        "{} {} {}",
        SPARKLE,
        console_style("Hi").cyan().bold(),
        console_style(format!("{}, how are you today?", name)).green()
    );
    println!();
}
```

---

## Step 4: Add Integration Test (`tests/integration_test.rs`)

Add a test to verify the new flag works:

```rust
#[test]
fn test_greet_flag() {
    cmd()
        .args(["--greet", "john"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hi john"));
}

#[test]
fn test_greet_flag_short() {
    cmd()
        .args(["-g", "alice"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hi alice"));
}
```

---

## Step 5: Build and Test

### Build the project:
```bash
cargo build
```

### Run the tests:
```bash
cargo test
```

### Try the new command:
```bash
# Basic usage
cargo run -- --greet john
# Output: 👋 Hi john, how are you today?

# Short flag
cargo run -- -g alice
# Output: 👋 Hi alice, how are you today?

# With verbose logging
cargo run -- -v --greet bob
# Output includes log messages

# Check help
cargo run -- --help
# Should show: -g, --greet <NAME>  Greet someone with a friendly message
```

---

## Complete Code Example

Here's the complete modified files:

### `src/cli.rs` (relevant parts):

```rust
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "my-cli", author, version, about)]
pub struct Args {
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    pub verbose: u8,

    #[arg(short, long, global = true)]
    pub quiet: bool,

    #[arg(short, long)]
    pub name: Option<String>,

    /// Greet someone with a friendly message
    #[arg(short, long)]
    pub greet: Option<String>,

    #[command(subcommand)]
    pub command: Option<Command>,
}
```

### `src/main.rs` (relevant parts):

```rust
fn main() -> ExitCode {
    let args = Args::parse_args();
    init_logger(args.log_level());

    // Handle --greet flag
    if let Some(name) = &args.greet {
        greet_user(name);
        return ExitCode::SUCCESS;
    }

    // Handle subcommands
    if let Some(command) = &args.command {
        // ... existing code
    }

    // Default behavior
    // ... existing code
}

fn greet_user(name: &str) {
    println!("👋 Hi {}, how are you today?", name);
    log::info!("Greeted user: {}", name);
}
```

---

## Adding as a Subcommand (Alternative)

Instead of a flag, you might want a subcommand:

```bash
cargo run -- greet john
```

### Update `src/cli.rs`:

```rust
#[derive(Subcommand, Debug, Clone)]
pub enum Command {
    // ... existing commands

    /// Greet someone with a friendly message
    #[command(name = "greet")]
    Greet {
        /// Name of the person to greet
        #[arg()]
        name: String,
        
        /// Use formal greeting
        #[arg(short, long)]
        formal: bool,
    },
}
```

### Update `src/main.rs`:

```rust
fn run_command(command: &Command) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        // ... existing commands
        
        Command::Greet { name, formal } => {
            if *formal {
                println!("Good day, {}. How may I assist you?", name);
            } else {
                println!("👋 Hi {}, how are you today?", name);
            }
        }
    }
    Ok(())
}
```

### Usage:
```bash
cargo run -- greet john
# Output: 👋 Hi john, how are you today?

cargo run -- greet john --formal
# Output: Good day, john. How may I assist you?
```

---

## Summary

| Step | File | Action |
|------|------|--------|
| 1 | `src/cli.rs` | Add `greet: Option<String>` field to `Args` struct |
| 2 | `src/main.rs` | Add logic to handle `--greet` flag |
| 3 | `src/main.rs` | Create `greet_user()` function |
| 4 | `tests/integration_test.rs` | Add test for the new flag |
| 5 | Terminal | Build and test with `cargo build && cargo test` |

---

## Next Steps

- 📖 Read the [clap documentation](https://docs.rs/clap) for more argument options
- 🎨 Explore `src/ui/style.rs` for styling options
- 🧪 Add more tests for edge cases
- 📝 Update your README with the new command

Happy coding! 🦀
