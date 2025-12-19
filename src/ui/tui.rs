//! Full Terminal UI module
//!
//! Provides a full-featured TUI using `ratatui` and `crossterm`.
//! Similar to Go's Bubble Tea or Python's Textual.

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Gauge, List, ListItem, Paragraph},
    Frame, Terminal,
};
use std::io::{self, Stdout};
use std::time::Duration;

/// TUI Application trait - implement this for your own apps
pub trait App {
    /// Handle input events
    fn handle_input(&mut self, key: KeyCode) -> bool;

    /// Render the UI
    fn render(&self, frame: &mut Frame);

    /// Get the app title
    fn title(&self) -> &str;
}

/// Initialize the terminal for TUI mode
pub fn init_terminal() -> io::Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    Terminal::new(backend)
}

/// Restore the terminal to normal mode
pub fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<()> {
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}

/// Run a TUI application
pub fn run_app<T: App>(app: &mut T) -> io::Result<()> {
    let mut terminal = init_terminal()?;

    loop {
        terminal.draw(|frame| app.render(frame))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    if !app.handle_input(key.code) {
                        break;
                    }
                }
            }
        }
    }

    restore_terminal(&mut terminal)?;
    Ok(())
}

/// Demo TUI Application
pub struct DemoApp {
    selected: usize,
    items: Vec<String>,
    progress: u16,
    logs: Vec<String>,
    counter: u32,
}

impl Default for DemoApp {
    fn default() -> Self {
        Self::new()
    }
}

impl DemoApp {
    pub fn new() -> Self {
        Self {
            selected: 0,
            items: vec![
                "🚀 Start Application".to_string(),
                "⚙️  Settings".to_string(),
                "📊 View Statistics".to_string(),
                "📁 Browse Files".to_string(),
                "❓ Help".to_string(),
                "🚪 Exit".to_string(),
            ],
            progress: 0,
            logs: vec![
                "[INFO] Application started".to_string(),
                "[DEBUG] Loading configuration...".to_string(),
                "[INFO] Ready".to_string(),
            ],
            counter: 0,
        }
    }

    fn next(&mut self) {
        self.selected = (self.selected + 1) % self.items.len();
    }

    fn previous(&mut self) {
        self.selected = self.selected.checked_sub(1).unwrap_or(self.items.len() - 1);
    }

    fn increment_progress(&mut self) {
        self.progress = (self.progress + 5).min(100);
        self.counter += 1;
        self.logs
            .push(format!("[INFO] Progress: {}%", self.progress));
        if self.logs.len() > 10 {
            self.logs.remove(0);
        }
    }
}

impl App for DemoApp {
    fn handle_input(&mut self, key: KeyCode) -> bool {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => return false,
            KeyCode::Up | KeyCode::Char('k') => self.previous(),
            KeyCode::Down | KeyCode::Char('j') => self.next(),
            KeyCode::Enter | KeyCode::Char(' ') => self.increment_progress(),
            KeyCode::Char('r') => {
                self.progress = 0;
                self.logs.push("[INFO] Progress reset".to_string());
            }
            _ => {}
        }
        true
    }

    fn render(&self, frame: &mut Frame) {
        let size = frame.area();

        // Create main layout
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(3), // Title
                Constraint::Min(10),   // Main content
                Constraint::Length(3), // Status bar
            ])
            .split(size);

        // Title
        let title = Paragraph::new(Text::styled(
            "🦀 Rust CLI Template - TUI Demo",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        );
        frame.render_widget(title, chunks[0]);

        // Main content - split into two columns
        let main_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(chunks[1]);

        // Left panel - Menu
        let items: Vec<ListItem> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let style = if i == self.selected {
                    Style::default()
                        .bg(Color::Cyan)
                        .fg(Color::Black)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                ListItem::new(Line::from(Span::styled(format!(" {} ", item), style)))
            })
            .collect();

        let menu = List::new(items)
            .block(
                Block::default()
                    .title(" Menu ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Yellow)),
            )
            .highlight_style(Style::default().add_modifier(Modifier::BOLD));
        frame.render_widget(menu, main_chunks[0]);

        // Right panel - split into info and logs
        let right_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(5),
                Constraint::Length(4),
                Constraint::Min(5),
            ])
            .split(main_chunks[1]);

        // Info panel
        let info = Paragraph::new(vec![
            Line::from(vec![
                Span::styled("Counter: ", Style::default().fg(Color::Gray)),
                Span::styled(
                    self.counter.to_string(),
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled("Selected: ", Style::default().fg(Color::Gray)),
                Span::styled(&self.items[self.selected], Style::default().fg(Color::Cyan)),
            ]),
        ])
        .block(
            Block::default()
                .title(" Info ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Green)),
        );
        frame.render_widget(info, right_chunks[0]);

        // Progress bar
        let gauge = Gauge::default()
            .block(
                Block::default()
                    .title(" Progress ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Magenta)),
            )
            .gauge_style(Style::default().fg(Color::Magenta).bg(Color::Black))
            .percent(self.progress)
            .label(format!("{}%", self.progress));
        frame.render_widget(gauge, right_chunks[1]);

        // Logs
        let log_items: Vec<ListItem> = self
            .logs
            .iter()
            .map(|log| {
                let style = if log.contains("[ERROR]") {
                    Style::default().fg(Color::Red)
                } else if log.contains("[WARN]") {
                    Style::default().fg(Color::Yellow)
                } else if log.contains("[DEBUG]") {
                    Style::default().fg(Color::Gray)
                } else {
                    Style::default().fg(Color::Green)
                };
                ListItem::new(Line::from(Span::styled(log, style)))
            })
            .collect();

        let logs = List::new(log_items).block(
            Block::default()
                .title(" Logs ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Blue)),
        );
        frame.render_widget(logs, right_chunks[2]);

        // Status bar
        let help_text = " ↑/↓: Navigate | Enter: Action | r: Reset | q: Quit ";
        let status = Paragraph::new(help_text)
            .style(Style::default().fg(Color::White).bg(Color::DarkGray))
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(status, chunks[2]);
    }

    fn title(&self) -> &str {
        "Demo TUI Application"
    }
}

/// Run the demo TUI application
pub fn demo_tui() -> io::Result<()> {
    let mut app = DemoApp::new();
    run_app(&mut app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demo_app_creation() {
        let app = DemoApp::new();
        assert_eq!(app.selected, 0);
        assert_eq!(app.progress, 0);
        assert!(!app.items.is_empty());
    }

    #[test]
    fn test_demo_app_navigation() {
        let mut app = DemoApp::new();
        app.next();
        assert_eq!(app.selected, 1);
        app.previous();
        assert_eq!(app.selected, 0);
    }

    #[test]
    fn test_demo_app_progress() {
        let mut app = DemoApp::new();
        app.increment_progress();
        assert_eq!(app.progress, 5);
        assert_eq!(app.counter, 1);
    }
}
