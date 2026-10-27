use crate::ui;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::Frame;

pub enum CurrentScreen {
    Battle,
    CharacterSheet,
    Exit,
    Game,
    Inventory,
    MainMenu,
    Settings,
}

pub struct App {
    pub current_screen: CurrentScreen,
    exit: bool,
    // ui: Ui,
    selected: usize,
}

impl App {
    pub fn new() -> Self {
        Self {
            current_screen: CurrentScreen::MainMenu,
            exit: false,
            // ui: Ui::new(),
            selected: 0,
        }
    }

    pub fn exit(&mut self) {
        self.current_screen = CurrentScreen::Exit;
        self.exit = true;
    }

    pub fn is_exit(&self) -> bool {
        self.exit
    }

    pub fn set_current_screen(&mut self, screen: CurrentScreen) {
        self.current_screen = screen;
    }

    pub fn current_screen(&self) -> &CurrentScreen {
        &self.current_screen
    }

    pub fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> std::io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| ui(frame, self))?;
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn handle_events(&mut self) -> std::io::Result<()> {
        // Implement event handling logic here
        match event::read()? {
            // Handle different events here
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event);
            },
            _ => {}
        }
        Ok(())
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) {    
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            _ => {}
        }
    }
}

fn ui(frame: &mut Frame, app: &App) {
    match app.current_screen() {
        CurrentScreen::MainMenu => ui::main_menu(frame),
        _ => {},
    }
}