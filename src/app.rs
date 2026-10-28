use crate::ui;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::Frame;
use crate::types::Vector2i;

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
    // pub current_buttons: Vec<ui::Button>,
    pub current_buttons_count: i32,
    pub button_selected: Vector2i,
}

impl App {
    pub fn new() -> Self {
        Self {
            current_screen: CurrentScreen::MainMenu,
            exit: false,
            current_buttons_count: 0,
            // ui: Ui::new(),
            // current_buttons: Vec::new(),
            button_selected: Vector2i { x: 0, y: 0 },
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

    // pub fn set_current_buttons(&mut self, buttons: Vec<ui::Button>) {
    //     self.current_buttons = buttons;
    // }

    pub fn set_button_selected(&mut self, cursor: (i32, i32)) {
        self.button_selected = Vector2i { x: cursor.0, y: cursor.1 };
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
            // KeyCode::Up => {
            //     if self.button_selected.y < self.current_buttons.len() as i32 {
            //         self.button_selected.y += 1;
            //     }
            // },
            // KeyCode::Down => {
            //     if self.button_selected.y > 0 {
            //         self.button_selected.y -= 1;
            //     }
            // },
            KeyCode::Left | KeyCode::Char('a') => {
                if self.button_selected.x > 0 {
                    self.button_selected.x -= 1;
                }
            },
            KeyCode::Right | KeyCode::Char('d') => {
                // self.current_buttons[self.button_selected.x as usize].is_highlighted_ = false;

                if self.button_selected.x < (self.current_buttons_count - 1) as i32 {
                    self.button_selected.x += 1;
                }

                // self.current_buttons[self.button_selected.x as usize].is_highlighted_ = true;
            },
            
            _ => {}
        }
    }
}

fn ui(frame: &mut Frame, app: &mut App) {
    
    match app.current_screen() {
        CurrentScreen::MainMenu => ui::main_menu(frame, app),
        _ => {},
    }
}