use std::io;

use crossterm::{
    event::DisableMouseCapture,
    event::EnableMouseCapture,
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{Terminal, backend::CrosstermBackend};

pub mod app;
pub mod dice;
pub mod entities;
pub mod items;
pub mod player;
pub mod ui;
pub mod types;


fn main() -> Result<(), Box<dyn std::error::Error>> {
    //Setup terminal
    // let mut stdout = io::stdout();
    // execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    // let backend = CrosstermBackend::new(stdout);
    // let mut terminal = Terminal::new(backend)?;

    let mut app = app::App::new();
    // app.run(&mut terminal)?;
    ratatui::run(|terminal| app.run(terminal)).unwrap();

    //restore terminal
    // execute!(
    //     terminal.backend_mut(),
    //     LeaveAlternateScreen,
    //     DisableMouseCapture
    // )?;
    Ok(())
}
