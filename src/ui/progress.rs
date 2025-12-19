//! Progress bars and spinners module
//!
//! Provides rich progress indicators using the `indicatif` crate.

use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::time::Duration;

/// Default spinner style (dots animation)
pub fn spinner_style() -> ProgressStyle {
    ProgressStyle::default_spinner()
        .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏")
        .template("{spinner:.cyan} {msg}")
        .expect("Invalid template")
}

/// Alternative spinner style (bouncing bar)
pub fn spinner_bounce_style() -> ProgressStyle {
    ProgressStyle::default_spinner()
        .tick_chars("▁▂▃▄▅▆▇█▇▆▅▄▃▂▁")
        .template("{spinner:.green} {msg}")
        .expect("Invalid template")
}

/// Default progress bar style
pub fn progress_style() -> ProgressStyle {
    ProgressStyle::default_bar()
        .template("{prefix:.bold.dim} [{bar:40.cyan/blue}] {pos}/{len} {msg}")
        .expect("Invalid template")
        .progress_chars("━━╾─")
}

/// Download-style progress bar
pub fn download_style() -> ProgressStyle {
    ProgressStyle::default_bar()
        .template("{prefix:.bold.dim} [{bar:40.green/white}] {bytes}/{total_bytes} ({eta})")
        .expect("Invalid template")
        .progress_chars("█▉▊▋▌▍▎▏  ")
}

/// Minimal progress bar style
pub fn minimal_style() -> ProgressStyle {
    ProgressStyle::default_bar()
        .template("{bar:40.cyan/blue} {percent}%")
        .expect("Invalid template")
        .progress_chars("▓▒░")
}

/// Create a new spinner with a message
pub fn create_spinner(message: &str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(spinner_style());
    pb.set_message(message.to_string());
    pb.enable_steady_tick(Duration::from_millis(80));
    pb
}

/// Create a new progress bar with a total count
pub fn create_progress_bar(total: u64, prefix: &str) -> ProgressBar {
    let pb = ProgressBar::new(total);
    pb.set_style(progress_style());
    pb.set_prefix(prefix.to_string());
    pb
}

/// Create a download-style progress bar
pub fn create_download_bar(total: u64, prefix: &str) -> ProgressBar {
    let pb = ProgressBar::new(total);
    pb.set_style(download_style());
    pb.set_prefix(prefix.to_string());
    pb
}

/// Task runner with spinner and completion status
pub struct TaskRunner {
    multi: MultiProgress,
}

impl Default for TaskRunner {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskRunner {
    /// Create a new task runner
    pub fn new() -> Self {
        Self {
            multi: MultiProgress::new(),
        }
    }

    /// Run a task with a spinner
    pub fn run_task<F, T>(&self, message: &str, task: F) -> T
    where
        F: FnOnce() -> T,
    {
        let spinner = self.multi.add(ProgressBar::new_spinner());
        spinner.set_style(spinner_style());
        spinner.set_message(message.to_string());
        spinner.enable_steady_tick(Duration::from_millis(80));

        let result = task();

        spinner.finish_with_message(format!("✓ {}", message));
        result
    }

    /// Run a task with a progress bar
    pub fn run_with_progress<F, T>(&self, total: u64, prefix: &str, task: F) -> T
    where
        F: FnOnce(&ProgressBar) -> T,
    {
        let pb = self.multi.add(ProgressBar::new(total));
        pb.set_style(progress_style());
        pb.set_prefix(prefix.to_string());

        let result = task(&pb);

        pb.finish_with_message("Done!");
        result
    }

    /// Add a progress bar to the multi-progress
    pub fn add_progress_bar(&self, total: u64, prefix: &str) -> ProgressBar {
        let pb = self.multi.add(ProgressBar::new(total));
        pb.set_style(progress_style());
        pb.set_prefix(prefix.to_string());
        pb
    }

    /// Add a spinner to the multi-progress
    pub fn add_spinner(&self, message: &str) -> ProgressBar {
        let pb = self.multi.add(ProgressBar::new_spinner());
        pb.set_style(spinner_style());
        pb.set_message(message.to_string());
        pb.enable_steady_tick(Duration::from_millis(80));
        pb
    }
}

/// Demo function showing various progress styles
pub fn demo_progress() {
    use std::thread;

    println!("\n📊 Progress Bar Demo\n");

    // Spinner demo
    let spinner = create_spinner("Loading configuration...");
    thread::sleep(Duration::from_secs(1));
    spinner.finish_with_message("✓ Configuration loaded");

    // Progress bar demo
    let pb = create_progress_bar(100, "Processing");
    for i in 0..100 {
        thread::sleep(Duration::from_millis(20));
        pb.inc(1);
        if i == 50 {
            pb.set_message("Halfway there!");
        }
    }
    pb.finish_with_message("Complete!");

    // Download bar demo
    let dl = create_download_bar(1024 * 1024, "Downloading");
    for _ in 0..100 {
        thread::sleep(Duration::from_millis(15));
        dl.inc(1024 * 10);
    }
    dl.finish_with_message("Downloaded!");

    println!("\n✅ Demo complete!\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_spinner() {
        let spinner = create_spinner("Test");
        assert_eq!(spinner.message(), "Test");
        spinner.finish();
    }

    #[test]
    fn test_create_progress_bar() {
        let pb = create_progress_bar(100, "Test");
        assert_eq!(pb.length(), Some(100));
        pb.finish();
    }

    #[test]
    fn test_task_runner() {
        let runner = TaskRunner::new();
        let result = runner.run_task("Test task", || 42);
        assert_eq!(result, 42);
    }
}
