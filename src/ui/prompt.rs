//! Interactive prompts module
//!
//! Provides interactive terminal prompts using the `dialoguer` crate.

use console::style;
use dialoguer::{theme::ColorfulTheme, Confirm, Input, MultiSelect, Password, Select};
use std::fmt::Display;

/// Get a styled theme for prompts
pub fn get_theme() -> ColorfulTheme {
    ColorfulTheme::default()
}

/// Prompt for text input
pub fn input<T>(prompt: &str) -> Result<T, dialoguer::Error>
where
    T: Clone + ToString + std::str::FromStr,
    <T as std::str::FromStr>::Err: Display + std::fmt::Debug,
{
    Input::with_theme(&get_theme())
        .with_prompt(prompt)
        .interact_text()
}

/// Prompt for text input with a default value
pub fn input_with_default<T>(prompt: &str, default: T) -> Result<T, dialoguer::Error>
where
    T: Clone + ToString + std::str::FromStr,
    <T as std::str::FromStr>::Err: Display + std::fmt::Debug,
{
    Input::with_theme(&get_theme())
        .with_prompt(prompt)
        .default(default)
        .interact_text()
}

/// Prompt for confirmation (yes/no)
pub fn confirm(prompt: &str) -> Result<bool, dialoguer::Error> {
    Confirm::with_theme(&get_theme())
        .with_prompt(prompt)
        .default(false)
        .interact()
}

/// Prompt for confirmation with a default value
pub fn confirm_with_default(prompt: &str, default: bool) -> Result<bool, dialoguer::Error> {
    Confirm::with_theme(&get_theme())
        .with_prompt(prompt)
        .default(default)
        .interact()
}

/// Prompt for password input (hidden)
pub fn password(prompt: &str) -> Result<String, dialoguer::Error> {
    Password::with_theme(&get_theme())
        .with_prompt(prompt)
        .interact()
}

/// Prompt for password with confirmation
pub fn password_with_confirm(prompt: &str) -> Result<String, dialoguer::Error> {
    Password::with_theme(&get_theme())
        .with_prompt(prompt)
        .with_confirmation("Confirm password", "Passwords do not match")
        .interact()
}

/// Prompt to select one item from a list
pub fn select<T: ToString>(prompt: &str, items: &[T]) -> Result<usize, dialoguer::Error> {
    Select::with_theme(&get_theme())
        .with_prompt(prompt)
        .items(items)
        .default(0)
        .interact()
}

/// Prompt to select one item from a list with details
pub fn select_with_details<T: ToString>(
    prompt: &str,
    items: &[T],
    details: &[&str],
) -> Result<usize, dialoguer::Error> {
    // Create items with details
    let display_items: Vec<String> = items
        .iter()
        .zip(details.iter())
        .map(|(item, detail)| format!("{} - {}", item.to_string(), style(detail).dim()))
        .collect();

    Select::with_theme(&get_theme())
        .with_prompt(prompt)
        .items(&display_items)
        .default(0)
        .interact()
}

/// Prompt to select multiple items from a list
pub fn multi_select<T: ToString>(
    prompt: &str,
    items: &[T],
) -> Result<Vec<usize>, dialoguer::Error> {
    MultiSelect::with_theme(&get_theme())
        .with_prompt(prompt)
        .items(items)
        .interact()
}

/// Prompt to select multiple items with some pre-selected
pub fn multi_select_with_defaults<T: ToString>(
    prompt: &str,
    items: &[T],
    defaults: &[bool],
) -> Result<Vec<usize>, dialoguer::Error> {
    MultiSelect::with_theme(&get_theme())
        .with_prompt(prompt)
        .items(items)
        .defaults(defaults)
        .interact()
}

/// Interactive menu with a title
pub struct Menu<'a> {
    title: &'a str,
    items: Vec<MenuItem<'a>>,
}

/// Menu item with label and optional description
pub struct MenuItem<'a> {
    pub label: &'a str,
    pub description: Option<&'a str>,
}

impl<'a> MenuItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            description: None,
        }
    }

    pub fn with_description(label: &'a str, description: &'a str) -> Self {
        Self {
            label,
            description: Some(description),
        }
    }
}

impl<'a> Menu<'a> {
    /// Create a new menu with a title
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            items: Vec::new(),
        }
    }

    /// Add an item to the menu
    pub fn add_item(mut self, item: MenuItem<'a>) -> Self {
        self.items.push(item);
        self
    }

    /// Add a simple text item
    pub fn add(mut self, label: &'a str) -> Self {
        self.items.push(MenuItem::new(label));
        self
    }

    /// Show the menu and return the selected index
    pub fn show(&self) -> Result<usize, dialoguer::Error> {
        let display_items: Vec<String> = self
            .items
            .iter()
            .map(|item| match item.description {
                Some(desc) => format!("{} {}", item.label, style(format!("({})", desc)).dim()),
                None => item.label.to_string(),
            })
            .collect();

        Select::with_theme(&get_theme())
            .with_prompt(self.title)
            .items(&display_items)
            .default(0)
            .interact()
    }
}

/// Demo function showing various prompt types
pub fn demo_prompts() -> Result<(), dialoguer::Error> {
    println!("\n🎯 Interactive Prompts Demo\n");

    // Text input
    let name: String = input_with_default("What's your name?", "World".to_string())?;
    println!("Hello, {}!\n", style(&name).green().bold());

    // Confirmation
    let continue_demo = confirm("Continue with the demo?")?;
    if !continue_demo {
        println!("Demo cancelled.");
        return Ok(());
    }

    // Selection
    let options = vec!["Option A", "Option B", "Option C"];
    let choice = select("Choose an option:", &options)?;
    println!("You selected: {}\n", style(options[choice]).cyan());

    // Multi-selection
    let features = vec!["Logging", "Progress bars", "TUI", "Prompts"];
    let selected = multi_select("Select features to enable:", &features)?;
    println!("Enabled features:");
    for idx in selected {
        println!("  • {}", style(features[idx]).green());
    }

    // Menu
    let menu_choice = Menu::new("Main Menu")
        .add_item(MenuItem::with_description(
            "New Project",
            "Create a new project",
        ))
        .add_item(MenuItem::with_description(
            "Open Project",
            "Open existing project",
        ))
        .add_item(MenuItem::with_description(
            "Settings",
            "Configure application",
        ))
        .add("Exit")
        .show()?;

    println!("\nMenu selection: {}", menu_choice);

    println!("\n✅ Demo complete!\n");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_menu_creation() {
        let menu = Menu::new("Test Menu").add("Item 1").add("Item 2");
        assert_eq!(menu.items.len(), 2);
    }

    #[test]
    fn test_menu_item_with_description() {
        let item = MenuItem::with_description("Test", "Description");
        assert_eq!(item.label, "Test");
        assert_eq!(item.description, Some("Description"));
    }
}
