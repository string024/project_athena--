use anyhow::Result;
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;
use std::io;

use project_athena::app::App;
use project_athena::config::{athena_dir, AppConfig};
use project_athena::store::bank::QuestionBank;

fn main() -> Result<()> {
    // Ensure ~/.athena/ exists
    let athena = athena_dir();
    std::fs::create_dir_all(&athena)?;

    // Load config
    let config = AppConfig::load().unwrap_or_default();

    // Load question bank
    let user_questions = athena.join("questions");
    let bank = QuestionBank::load(
        if user_questions.exists() { Some(user_questions.as_path()) } else { None }
    )?;

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Set panic hook to restore terminal
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        original_hook(panic_info);
    }));

    // Run the app
    let mut app = App::new(bank, config);
    let result = app.run(&mut terminal);

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    result
}
