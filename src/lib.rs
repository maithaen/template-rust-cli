//! # My CLI Library
//!
//! This is the library crate for the CLI application.
//! It contains the core logic that can be tested independently.

pub mod cli;
pub mod ui;

use log::{debug, info, trace};

/// Application configuration
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub name: Option<String>,
}

impl AppConfig {
    /// Create a new AppConfig
    pub fn new(name: Option<String>) -> Self {
        Self { name }
    }
}

/// Run the main application logic
pub fn run(config: AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    trace!("Entering run function");
    debug!("Configuration: {:?}", config);

    match config.name {
        Some(name) => {
            info!("Hello, {}!", name);
            println!("👋 Hello, {}!", name);
        }
        None => {
            info!("Hello, World!");
            println!("👋 Hello, World!");
        }
    }

    trace!("Exiting run function");
    Ok(())
}

/// Example function demonstrating error handling
pub fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Cannot divide by zero".to_string())
    } else {
        Ok(a / b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_divide_success() {
        let result = divide(10.0, 2.0);
        assert_eq!(result, Ok(5.0));
    }

    #[test]
    fn test_divide_by_zero() {
        let result = divide(10.0, 0.0);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Cannot divide by zero");
    }

    #[test]
    fn test_app_config_new() {
        let config = AppConfig::new(Some("Test".to_string()));
        assert_eq!(config.name, Some("Test".to_string()));
    }

    #[test]
    fn test_app_config_none() {
        let config = AppConfig::new(None);
        assert_eq!(config.name, None);
    }
}
