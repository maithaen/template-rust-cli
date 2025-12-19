//! Styled text and colors module
//!
//! Provides utilities for colorful, styled terminal output using the `console` crate.

use console::{style, Emoji, Style, Term};

/// Emoji constants for rich output
pub static ROCKET: Emoji<'_, '_> = Emoji("🚀 ", "");
pub static CHECK: Emoji<'_, '_> = Emoji("✅ ", "[OK] ");
pub static CROSS: Emoji<'_, '_> = Emoji("❌ ", "[ERR] ");
pub static WARN: Emoji<'_, '_> = Emoji("⚠️  ", "[WARN] ");
pub static INFO: Emoji<'_, '_> = Emoji("ℹ️  ", "[INFO] ");
pub static SPARKLE: Emoji<'_, '_> = Emoji("✨ ", "* ");
pub static PACKAGE: Emoji<'_, '_> = Emoji("📦 ", "");
pub static FOLDER: Emoji<'_, '_> = Emoji("📁 ", "");
pub static GEAR: Emoji<'_, '_> = Emoji("⚙️  ", "");
pub static CLOCK: Emoji<'_, '_> = Emoji("⏱️  ", "");

/// Styled text helper for success messages
pub fn success(message: &str) -> String {
    format!("{}{}", CHECK, style(message).green().bold())
}

/// Styled text helper for error messages
pub fn error(message: &str) -> String {
    format!("{}{}", CROSS, style(message).red().bold())
}

/// Styled text helper for warning messages
pub fn warning(message: &str) -> String {
    format!("{}{}", WARN, style(message).yellow())
}

/// Styled text helper for info messages
pub fn info(message: &str) -> String {
    format!("{}{}", INFO, style(message).cyan())
}

/// Print a styled header/title
pub fn print_header(title: &str) {
    let term = Term::stdout();
    let width = term.size().1 as usize;
    let _padding = "═".repeat(width.saturating_sub(title.len() + 4) / 2);

    println!();
    println!(
        "{}",
        style(format!("╔{}╗", "═".repeat(width.saturating_sub(2)))).cyan()
    );
    println!(
        "{}",
        style(format!(
            "║{:^width$}║",
            title,
            width = width.saturating_sub(2)
        ))
        .cyan()
        .bold()
    );
    println!(
        "{}",
        style(format!("╚{}╝", "═".repeat(width.saturating_sub(2)))).cyan()
    );
    println!();
}

/// Print a styled section header
pub fn print_section(title: &str) {
    println!();
    println!("{} {}", style("▶").cyan().bold(), style(title).bold());
    println!("{}", style("─".repeat(40)).dim());
}

/// Print a key-value pair with styling
pub fn print_kv(key: &str, value: &str) {
    println!(
        "  {} {} {}",
        style(key).bold(),
        style("→").dim(),
        style(value).green()
    );
}

/// Print a bullet point item
pub fn print_bullet(item: &str) {
    println!("  {} {}", style("•").cyan(), item);
}

/// Print a numbered item
pub fn print_numbered(num: usize, item: &str) {
    println!("  {} {}", style(format!("{}.", num)).cyan().bold(), item);
}

/// Create a styled panel/box around text
pub fn print_panel(title: &str, content: &[&str]) {
    let max_len = content
        .iter()
        .map(|s| s.len())
        .max()
        .unwrap_or(0)
        .max(title.len())
        + 4;

    println!();
    println!(
        "{}",
        style(format!(
            "┌─ {} {}",
            title,
            "─".repeat(max_len - title.len())
        ))
        .cyan()
    );
    for line in content {
        println!("{} {}", style("│").cyan(), line);
    }
    println!("{}", style(format!("└{}", "─".repeat(max_len + 3))).cyan());
    println!();
}

/// Get a predefined style for different message types
pub fn get_style(style_type: &str) -> Style {
    match style_type {
        "success" => Style::new().green().bold(),
        "error" => Style::new().red().bold(),
        "warning" => Style::new().yellow(),
        "info" => Style::new().cyan(),
        "dim" => Style::new().dim(),
        "bold" => Style::new().bold(),
        "highlight" => Style::new().magenta().bold(),
        _ => Style::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_success_message() {
        let msg = success("Test passed");
        assert!(msg.contains("Test passed"));
    }

    #[test]
    fn test_error_message() {
        let msg = error("Test failed");
        assert!(msg.contains("Test failed"));
    }

    #[test]
    fn test_info_message() {
        let msg = info("Information");
        assert!(msg.contains("Information"));
    }

    #[test]
    fn test_warning_message() {
        let msg = warning("Caution");
        assert!(msg.contains("Caution"));
    }
}
