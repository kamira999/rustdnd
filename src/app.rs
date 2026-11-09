use crate::entities::Attribute::{self, Strength};
use crate::{player, ui};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::Frame;
use ratatui::symbols::border::DOUBLE;
use crate::types::Vector2i;
use crate::player::{ClassType, DOUBLE_ATTRIBUTE_PIVOT, MAXIMUM_ATTRIBUTE_POINTS_IN_CREATOR, MINIMUM_ATTRIBUTE_POINTS_IN_CREATOR, Player};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrentScreen {
    Battle,
    CharacterSheet,
    CharacterCreator,
    ClassSelection,
    AttributeAllocation,
    Exit,
    Game,
    Inventory,
    MainMenu, #[default]
    Settings,
}

pub struct App {
    pub current_screen: CurrentScreen,
    exit: bool,
    pub current_buttons_count_x: i32,
    pub current_buttons_count_y: i32,
    pub button_selected: Vector2i,
    pub player: Option<Player>,
    pub is_typing: bool,
    pub text_input: String,
    pub class_selected: Option<ClassType>,
    // pub class_selected_index: Option<usize>,
}

impl App {
    pub fn new() -> Self {
        Self {
            current_screen: CurrentScreen::MainMenu,
            exit: false,
            current_buttons_count_x: 0,
            current_buttons_count_y: 0,
            button_selected: Vector2i { x: 0, y: 0 },
            player: None,
            is_typing: false,
            text_input: String::new(),
            class_selected: None,
            // class_selected_index: None,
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
        self.button_selected = Vector2i { x: 0, y: 0 }; // Reset button selection for new screen
        self.current_buttons_count_x = 0; // Reset button count for new screen
        self.current_buttons_count_y = 0; // Reset button count for new screen
    }

    pub fn current_screen(&self) -> &CurrentScreen {
        &self.current_screen
    }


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
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event);
            },
            _ => {}
        }
        Ok(())
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) {    
        if !self.is_typing{
            match key_event.code {
                KeyCode::Char('q') => {
                    if self.current_screen == CurrentScreen::MainMenu {
                        self.exit();
                    } else if self.current_screen == CurrentScreen::AttributeAllocation || self.current_screen == CurrentScreen::ClassSelection {
                        ui::open_character_creator(self);
                    }else {
                        ui::open_main_menu(self);
                    }
                },
                KeyCode::Up | KeyCode::Char('w') => {
                    if self.button_selected.y > 0 {
                        self.button_selected.y -= 1;
                    }
                },
                KeyCode::Down | KeyCode::Char('s') => {
                    if self.button_selected.y < (self.current_buttons_count_y - 1) as i32 {
                        self.button_selected.y += 1;
                    }
                },
                KeyCode::Left | KeyCode::Char('a') => {
                    if self.button_selected.x > 0 {
                        self.button_selected.x -= 1;
                    }else if self.current_screen == CurrentScreen::ClassSelection {
                        self.button_selected.x = (self.current_buttons_count_x - 1) as i32;
                    }

                    if self.current_screen == CurrentScreen::ClassSelection {
                        self.handle_selected_class_change();
                    }
                },
                KeyCode::Right | KeyCode::Char('d') => {

                    if self.button_selected.x < (self.current_buttons_count_x - 1) as i32 {
                        self.button_selected.x += 1;
                    }else if self.current_screen == CurrentScreen::ClassSelection {
                        self.button_selected.x = 0;
                    }

                    if self.current_screen == CurrentScreen::ClassSelection {
                        self.handle_selected_class_change();
                    }
                },
                KeyCode::Enter => {
                    match self.current_screen {
                        CurrentScreen::CharacterCreator => {
                            self.handle_character_creator_selection();
                        },
                        CurrentScreen::ClassSelection => {
                            self.handle_class_selection();
                        },
                        CurrentScreen::AttributeAllocation => {
                            self.handle_attribute_allocation();
                        },
                        CurrentScreen::MainMenu => {
                            self.handle_main_menu_selection();
                        },
                        _ => {}
                    }
                },
                _ => {}
            }
        // If the user is typing, handle text input for the name field
        }else{
            match key_event.code {
                KeyCode::Esc | KeyCode::Enter => {
                    self.is_typing = false;
                    self.player.as_mut().unwrap().name = self.text_input.clone();
                    self.text_input.clear();
                },
                KeyCode::Char(c) => {
                    if self.text_input.len() < crate::player::MAX_NAME_LENGTH {
                        self.text_input.push(c);
                    }
                },
                KeyCode::BackTab | KeyCode::Backspace => {
                    self.text_input.pop();
                },
                _ => {}
            }
        }
    }

    fn handle_main_menu_selection(&mut self) {
        match self.button_selected.x {
            0 => {
                // New Game
                self.set_current_screen(CurrentScreen::CharacterCreator);
                self.player = Some(Player::default());
            },
            1 => {
                // Load Game
                // Implement load game logic here
            },
            2 => {
                // Character sheet
                self.set_current_screen(CurrentScreen::CharacterSheet);
                self.button_selected = Vector2i { x: 0, y: 0 }; // Reset button selection for character sheet
                self.current_buttons_count_x = ui::CHARACTER_CREATOR_BUTTON_COUNT_X as i32; // Reset button count for character sheet
                self.current_buttons_count_y = 0; // Reset button count for character sheet
            },
            3 => {
                //Setings
                self.set_current_screen(CurrentScreen::Settings);
            },
            _ => {}
        }
    }

    pub fn handle_character_creator_selection(&mut self) {
        match self.button_selected.x {
            0 => {
                // Edit Attributes
                self.set_current_screen(CurrentScreen::AttributeAllocation);
                self.button_selected = Vector2i { x: 0, y: 0 }; // Reset button selection for attribute allocation
                self.current_buttons_count_x = ui::ATTRIBUTE_ALLOCATION_BUTTON_COUNT_X as i32;
                self.current_buttons_count_y = ui::ATTRIBUTE_ALLOCATION_BUTTON_COUNT_Y as i32; // Reset button count for attribute allocation
            },
            1 => {
                // Edit Name
                self.is_typing = true;
            },
            2 => { 
                // Select Class
                self.set_current_screen(CurrentScreen::ClassSelection);
                self.class_selected = Some(player::ClassType::default_barbarian());
                self.button_selected = Vector2i { x: 0, y: 0 };
                self.current_buttons_count_x = ui::CLASS_SELECTION_BUTTON_COUNT_X as i32;
                self.current_buttons_count_y = 0; 
            },
            3 => {
                // Start Game
                self.set_current_screen(CurrentScreen::Battle);
            },
            _ => unreachable!(),
        }
    }

    pub fn handle_class_selection(&mut self) {
        self.player.as_mut().unwrap().class_type = self.class_selected.clone().unwrap();
        self.set_current_screen(CurrentScreen::CharacterCreator);
    }

    pub fn handle_selected_class_change(&mut self) {
        match self.button_selected.x {
            0 => {
                self.class_selected = Some(player::ClassType::default_barbarian());
            },
            1 => {
                self.class_selected = Some(player::ClassType::default_fighter());
            },
            2 => {
                self.class_selected = Some(player::ClassType::default_warden());
            }
            3 => {
                self.class_selected = Some(player::ClassType::default_mystic_gambler());
            }
            _ => {}
        }
    }

    pub fn handle_attribute_allocation(&mut self) {
        let player = self.player.as_mut().unwrap();
        match self.button_selected {
            
            ui::STR_ATTRIBUTE_MINUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Strength, -1);
            }

            ui::DEX_ATTRIBUTE_MINUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Dexterity, -1);
            }

            ui::CON_ATTRIBUTE_MINUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Constitution, -1);
            }

            ui::INT_ATTRIBUTE_MINUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Intelligence, -1);
            }

            ui::WIS_ATTRIBUTE_MINUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Wisdom, -1);
            }

            ui::CHA_ATTRIBUTE_MINUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Charisma, -1);
            }

            ui::STR_ATTRIBUTE_PLUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Strength, 1);
            }

            ui::DEX_ATTRIBUTE_PLUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Dexterity, 1);
            }

            ui::CON_ATTRIBUTE_PLUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Constitution, 1);
            }

            ui::INT_ATTRIBUTE_PLUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Intelligence, 1);
            }

            ui::WIS_ATTRIBUTE_PLUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Wisdom, 1);
            }

            ui::CHA_ATTRIBUTE_PLUS_CURSOR => {
                allocate_attribute_point(player, Attribute::Charisma, 1);
            }
            _ => {}
        }
    }

}

fn allocate_attribute_point(player: &mut Player, attribute: Attribute, x: i32){
    
    let attribute = match attribute {
        Attribute::Strength => &mut player.attributes.strength,
        Attribute::Constitution => &mut player.attributes.constitution,
        Attribute::Dexterity => &mut player.attributes.dexterity,
        Attribute::Intelligence => &mut player.attributes.intelligence,
        Attribute::Wisdom => &mut player.attributes.wisdom,
        Attribute::Charisma => &mut player.attributes.charisma,
    };

    if x > 0 && player.unallocated_attribute_points > 0 && *attribute >= DOUBLE_ATTRIBUTE_PIVOT - 1 && *attribute < MAXIMUM_ATTRIBUTE_POINTS_IN_CREATOR{
        *attribute += 1;        
        player.unallocated_attribute_points -= 2;
    }else if x > 0 && player.unallocated_attribute_points > 0 && *attribute < MAXIMUM_ATTRIBUTE_POINTS_IN_CREATOR{
        *attribute += 1;        
        player.unallocated_attribute_points -= 1;
    }else if x < 0 && *attribute > DOUBLE_ATTRIBUTE_PIVOT  - 1 && *attribute > MINIMUM_ATTRIBUTE_POINTS_IN_CREATOR {
        *attribute -= 1;
        player.unallocated_attribute_points += 2;
    }else if x < 0  && *attribute > MINIMUM_ATTRIBUTE_POINTS_IN_CREATOR {
        *attribute -= 1;
        player.unallocated_attribute_points += 1;
    }
}

fn ui(frame: &mut Frame, app: &mut App) {
    let window_inner = ui::window(frame, app);

    match app.current_screen() {
        CurrentScreen::MainMenu => ui::main_menu(frame, app, window_inner),
        CurrentScreen::CharacterSheet => ui::character_sheet(frame, app, window_inner),
        CurrentScreen::CharacterCreator => {
            app.current_buttons_count_x = ui::CHARACTER_CREATOR_BUTTON_COUNT_X as i32; // Set button count for character creator
            app.current_buttons_count_y = 0; // Set button count for character creator
            ui::character_creator(frame, app, window_inner);
        },
        CurrentScreen::ClassSelection => ui::class_selection(frame, app, window_inner),
        CurrentScreen::AttributeAllocation => ui::attribute_allocation(frame, app, window_inner),
        CurrentScreen::Battle => ui::battle(frame, app, window_inner),
        _ => {},
    }
}