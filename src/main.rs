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
pub mod players;
pub mod ui;

// use std::{env::set_current_dir, io};

// use ratatui::{
//     buffer::Buffer,
//     layout::Rect,
//     style::Stylize,
//     symbols::border,
//     text::{Line, Text},
//     widgets::{Block, Paragraph, Widget},
//     DefaultTerminal, Frame,
// };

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

// #[derive(Debug, Default)]
// pub struct App{
//     counter: u8,
//     exit: bool,
// }

// impl App {
//     pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
//         while !self.exit {
//             terminal.draw(|frame| self.draw(frame))?;
//             self.handle_events()?;
//         }
//         Ok(())
//     }

//     pub fn draw(&self, frame: &mut Frame) {
//         frame.render_widget(self, frame.area());
//     }

//     pub fn handle_events(&mut self) -> io::Result<()> {
//         match event::read()? {
//             // it's important to check that the event is a key press event as
//             // crossterm also emits key release and repeat events on Windows.
//             Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
//                 self.handle_key_event(key_event);
//             },
//             _ => {}
//         }

//         Ok(())
//     }

//     pub fn handle_key_event(&mut self, key_event: KeyEvent) {
//         match key_event.code {
//             KeyCode::Char('q') => self.exit(),
//             KeyCode::Left => self.decrement_counter(),
//             KeyCode::Right => self.increment_counter(),
//             _ => {}
//         }
//     }

//     pub fn exit(&mut self) {
//         self.exit = true;
//     }

//     pub fn decrement_counter(&mut self) {
//         if self.counter > 0 {
//             self.counter -= 1;
//         }
//     }

//     pub fn increment_counter(&mut self) {
//         self.counter += 1;
//     }
// }

// impl Widget for &App{
//     fn render(self, area: Rect, buf: &mut Buffer)
//     // where
//     //     Self: Sized
//     {
//         let title = Line::from("Terminal DnD").bold();
//         let instructions = Line::from(vec![
//             " Decrement ".into(),
//             "<Left>".blue().bold(),
//             " Increment ".into(),
//             "<Right>".blue().bold(),
//             " Quit ".into(),
//             "<Q>".blue().bold()
//             ]);

//         let block = Block::bordered()
//             .title(title.centered())
//             .title_bottom(instructions.centered())
//             .border_set(border::THICK);

//         let counter_text = Text::from(vec![Line::from(vec!["Value: ".into(), self.counter.to_string().yellow().into()])]);

//         Paragraph::new(counter_text)
//             .centered()
//             .block(block)
//             .render(area, buf);
//     }
// }
