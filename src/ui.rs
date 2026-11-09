use ratatui::{
    Frame, buffer::Buffer, layout::{
        Constraint,
        Direction::{self, Horizontal},
        Layout, Margin, Rect,
    }, macros::constraint, style::{Style, Stylize}, symbols::border, text::{Line, Text}, widgets::{Bar, Block, Borders, Paragraph, Widget},
};

use crate::{
    app::{App, CurrentScreen}, player::{
        self, ClassData, 
    }, types::{self, Vector2i},
};

const MAIN_MENU_BOTTOM_BAR_HEIGHT: u16 = 1;
const MAIN_MENU_TOP_BAR_HEIGHT: u16 = 1;
const MAIN_MENU_BUTTONS_X: u16 = 4;
const MAIN_MENU_BUTTONS_Y: u16 = 1;
const BUTTON_HEIGHT: u16 = 1;

pub fn window(frame: &mut Frame, app: &mut App) -> Rect {
    let window_title = Line::from("Terminal DnD").bold();
    let window_block = Block::bordered()
        .title(window_title.centered())
        .border_set(border::THICK)
        .border_style(Style::default().red());
    let window_area = frame.area();
    let inner = window_block.inner(window_area);

    //Render 'window'
    frame.render_widget(window_block, frame.area());

    return inner;
}

pub fn open_main_menu(app: &mut App) {
    app.set_current_screen(CurrentScreen::MainMenu);
    app.button_selected = Vector2i { x: 0, y: 0 };
    app.current_buttons_count_x = MAIN_MENU_BUTTONS_X as i32;
    app.current_buttons_count_y = MAIN_MENU_BUTTONS_Y as i32;
}

pub fn main_menu(frame: &mut Frame, app: &mut App, outer_area: Rect) {
    // Implement the main menu drawing logic here
    // let window_inner = window(frame, app);
    // let outer_area = window_inner;
    let outer_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(MAIN_MENU_TOP_BAR_HEIGHT),
            Constraint::Min(0),
            Constraint::Length(MAIN_MENU_BOTTOM_BAR_HEIGHT),
        ])
        .split(outer_area);

    let menu_title = Line::from("Main Menu").bold();

    let outer_block = Block::bordered()
        // .title(menu_title.centered())
        // .border_style(Style::default().red())
        .border_set(border::PLAIN);

    let instructions = Line::from(vec![
        " Left Right Up & Down - navigate | Enter - select | q - exit ".into(),
    ]);

    let inner_area = outer_block.inner(outer_layout[1]);
    let inner_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(BUTTON_HEIGHT)])
        .split(inner_area);

    // Render buttons and partial button logic
    app.current_buttons_count_x = MAIN_MENU_BUTTONS_X as i32;
    app.current_buttons_count_y = MAIN_MENU_BUTTONS_Y as i32;
    let button_constraints = {
        let mut vec = Vec::new();
        for _ in 0..MAIN_MENU_BUTTONS_X {
            vec.push(Constraint::Min(0));
        }
        vec
    };

    let button_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(button_constraints)
        .split(inner_layout[1]);

    // frame.render_widget(inner_block, inner_area);

    //Render mainmenu outer
    frame.render_widget(menu_title.centered(), outer_layout[0]);
    frame.render_widget(outer_block, outer_layout[1]);
    frame.render_widget(instructions.centered(), outer_layout[2]);

    frame.render_widget(
        Line::from(vec![
            "Selected button: ".to_string().into(),
            format!("{:?}", app.button_selected).to_string().into(),
        ]),
        inner_layout[0],
    );

    //render buttons
    let mut new_game_button = Button::new("New Game", 0, 0, false);
    if app.button_selected == new_game_button.coords {
        new_game_button.is_highlighted_ = true;
    }
    frame.render_widget(
        &new_game_button,
        button_layout[new_game_button.coords.x as usize],
    );

    let mut load_game_button = Button::new("Load Game", 1, 0, false);
    if app.button_selected == load_game_button.coords {
        load_game_button.is_highlighted_ = true;
    }
    frame.render_widget(
        &load_game_button,
        button_layout[load_game_button.coords.x as usize],
    );

    let mut char_sheet_button = Button::new("Character Sheet", 2, 0, false);
    if app.button_selected == char_sheet_button.coords {
        char_sheet_button.is_highlighted_ = true;
    }
    frame.render_widget(
        &char_sheet_button,
        button_layout[char_sheet_button.coords.x as usize],
    );

    let mut settings_button = Button::new("Settings", 3, 0, false);
    if app.button_selected == settings_button.coords {
        settings_button.is_highlighted_ = true;
    }
    frame.render_widget(
        &settings_button,
        button_layout[settings_button.coords.x as usize],
    );
}

pub fn character_sheet(frame: &mut Frame, app: &mut App, outer_area: Rect) {
    // Implement the character sheet drawing logic here
    let outer_block = Block::bordered()
        .title(Line::from("Character Sheet").centered())
        .border_set(border::THICK)
        .borders(Borders::TOP);

    let inner_area = outer_block.inner(outer_area);
    let inner_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(BUTTON_HEIGHT)])
        .split(inner_area);

    frame.render_widget(outer_block, outer_area);

    // frame.render_widget(
    //     Line::from(vec![
    //         "Selected button: ".to_string().into(),
    //         format!("{:?}", app.button_selected).to_string().into(),
    //     ]),
    //     inner_layout[0],
    // );

    if app.player.is_none() {
        frame.render_widget(
            Line::from("No player character loaded. Please create a character."),
            inner_layout[0],
        );
    } else {
        // Render the character sheet details here
        let player = app.player.as_ref().unwrap();
        let character_info = format!(
            "Name: {}\nClass: {}\nLevel: {}\nHP: {}\nAC: {}",
            player.name,
            player.class_type.to_string(),
            player.level,
            player.health,
            player.get_armor_class()
        );
        frame.render_widget(
            Paragraph::new(character_info).block(Block::bordered()),
            inner_layout[0],
        );
    }
}

pub const CHARACTER_CREATOR_BUTTON_COUNT_X: u16 = 4;

pub fn character_creator(frame: &mut Frame, app: &mut App, outer_area: Rect) {
    assert_eq!(
        app.current_buttons_count_x,
        CHARACTER_CREATOR_BUTTON_COUNT_X as i32
    );
    let player = app.player.as_mut().unwrap();
    let outer_block = Block::bordered()
        .title(Line::from("Character Creator").centered())
        .border_set(border::THICK)
        .borders(Borders::TOP);

    let inner_area = outer_block
        .inner(outer_area)
        .centered_horizontally(Constraint::Length(50 + player::MAX_NAME_LENGTH as u16));
    // inner_area.centered_horizontally(Constraint::Length(50));

    // let inner_block = Block::bordered()
    //     .title(Line::from("Character Details").centered())
    //     .border_set(border::THICK)
    //     .borders(Borders::ALL);

    let inner_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),             // For name, class, level
            Constraint::Min(0),                // For attributes and Buttons
            Constraint::Length(BUTTON_HEIGHT), // For buttons
        ])
        .split(inner_area);

    frame.render_widget(outer_block, outer_area);

    let attribute_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(50), // STR, DEX, CON
            Constraint::Percentage(50), // INT WIS CHAS
        ])
        .split(inner_layout[1]);

    // Render the character creation details here
    frame.render_widget(
        Line::from(vec![
            "Name: ".into(),
            player.name.clone().into(),
            " | Class: ".into(),
            player.class_type.to_string().into(),
            " | Level: ".into(),
            player.level.to_string().into(),
            // app.button_selected.x.to_string().into(),
        ]),
        // .centered(),
        inner_layout[0],
    );

    let left_attributes_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // STR
            Constraint::Length(1), // DEX
            Constraint::Length(1), // CON
        ])
        .split(attribute_layout[0]);
    frame.render_widget(
        Line::from(vec![
            "STR: ".into(),
            player.attributes.strength.to_string().into(),
        ]),
        left_attributes_layout[0],
    );
    frame.render_widget(
        Line::from(vec![
            "DEX: ".into(),
            player.attributes.dexterity.to_string().into(),
        ]),
        left_attributes_layout[1],
    );
    frame.render_widget(
        Line::from(vec![
            "CON: ".into(),
            player.attributes.constitution.to_string().into(),
        ]),
        left_attributes_layout[2],
    );

    let right_attributes_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // INT
            Constraint::Length(1), // WIS
            Constraint::Length(1), // CHA
        ])
        .split(attribute_layout[1]);
    frame.render_widget(
        Line::from(vec![
            "INT: ".into(),
            player.attributes.intelligence.to_string().into(),
        ]),
        right_attributes_layout[0],
    );
    frame.render_widget(
        Line::from(vec![
            "WIS: ".into(),
            player.attributes.wisdom.to_string().into(),
        ]),
        right_attributes_layout[1],
    );
    frame.render_widget(
        Line::from(vec![
            "CHA: ".into(),
            player.attributes.charisma.to_string().into(),
        ]),
        right_attributes_layout[2],
    );

    let buttons_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(player::MAX_NAME_LENGTH as u16),
            Constraint::Min(0),
            Constraint::Min(0),
        ])
        .split(inner_layout[2]);

    let mut edit_attributes_button = Button::new("Edit Attributes", 0, 0, false);
    if app.button_selected == edit_attributes_button.coords {
        edit_attributes_button.is_highlighted_ = true;
    }
    frame.render_widget(
        &edit_attributes_button,
        buttons_layout[edit_attributes_button.coords.x as usize],
    );

    let mut edit_name_button = Button::new("Edit Name", 1, 0, false);
    if app.button_selected == edit_name_button.coords {
        edit_name_button.is_highlighted_ = true;
    }
    if app.is_typing {
        edit_name_button.text(app.text_input.as_str());
    }
    frame.render_widget(
        &edit_name_button,
        buttons_layout[edit_name_button.coords.x as usize],
    );

    let mut select_class_button = Button::new("Select Class", 2, 0, false);
    if app.button_selected == select_class_button.coords {
        select_class_button.is_highlighted_ = true;
    }
    frame.render_widget(
        &select_class_button,
        buttons_layout[select_class_button.coords.x as usize],
    );

    let mut finish_button = Button::new("Finish", 3, 0, false);
    if app.button_selected == finish_button.coords {
        finish_button.is_highlighted_ = true;
    }
    frame.render_widget(
        &finish_button,
        buttons_layout[finish_button.coords.x as usize],
    );
}

pub fn open_character_creator(app: &mut App) {
    app.set_current_screen(CurrentScreen::CharacterCreator);
    app.button_selected = Vector2i { x: 0, y: 0 };
    app.current_buttons_count_x = CHARACTER_CREATOR_BUTTON_COUNT_X as i32;
    app.current_buttons_count_y = 0; // Only one row of buttons in character creator
}

const MAX_LINE_LENGTH: u16 = 110; //IDFK
const MAX_DESCRIPTION_LENGTH: u16 = 50; //IDFK
const MIN_DESCRIPTION_HEIGHT: u16 = 6;
pub const CLASS_SELECTION_BUTTON_COUNT_X: u16 = player::CLASS_TYPES_COUNT as u16;

use crate::player::ClassType::*;

pub fn class_selection(frame: &mut Frame, app: &mut App, outer_area: Rect) {
    let class_selected = app.class_selected.as_mut().unwrap();
    let class_title = Line::from(class_selected.to_string());
    let class_data: &mut ClassData = match class_selected {
        Barbarian(d) |
        // Bard(d) |
        // Cleric(d) |
        // Druid(d) |
        Fighter(d) | 
        // Monk(d) | 
        MysticGambler(d) |
        // Paladin(d) |
        // Ranger(d) |
        // Rogue(d) |
        // Sorcerer(d) |
        Warden(d)// |
        // Warlock(d) |
        // Wizard(d)
        => d,
    };


    let title_block = Block::bordered()
        .title(Line::from("Class Selection").centered())
        .border_set(border::THICK)
        .borders(Borders::TOP);

    let inner_area = title_block.inner(outer_area);
    frame.render_widget(title_block, outer_area);
    let inner_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(2), // Left arrow
            Constraint::Min(0),    // Class Data
            Constraint::Length(2), // Right arrow
        ])
        .split(inner_area);
    frame.render_widget(
        Line::from("<-").style(Style::default().bold()).centered(), 
        inner_layout[0].centered_vertically(Constraint::Length(1))
    );
    frame.render_widget(
        Line::from("->").style(Style::default().bold()).centered(),
         inner_layout[2].centered_vertically(Constraint::Length(1))
    );

    // frame.render_widget(Line::from("This is where the class_info will display").centered(), inner_layout[1]);
    let class_rect = inner_layout[1].inner(Margin {
        horizontal: 4,
        vertical: 0,
    });
    let class_block = Block::default()
        .title(Line::from(class_title))
        .borders(Borders::TOP);
    let class_inner = class_block.inner(class_rect);
    frame.render_widget(class_block, class_rect);
    let class_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(MIN_DESCRIPTION_HEIGHT), //For class description
            Constraint::Min(0), //For abilities
            // Constraint::Length(1), //For debug
        ])
        .split(class_inner);

    // frame.render_widget(Line::from(format!("{:?}", app.button_selected)), class_layout[2]);

    let description_rect = class_layout[0];
    frame.render_widget(Text::from(
        // class_data.description
        //     .clone()
        //     .chars()
        //     .collect::<Vec<char>>()
        //     .chunks(MAX_LINE_LENGTH as usize)
        //     .map(|c| Line::from(c.iter().collect::<String>()))
        //     .collect::<Vec<Line>>()
        str_to_lines(class_data.description.as_str(), MAX_LINE_LENGTH as usize)
        
        ), 
        
        description_rect);

    let abilities_rect = class_layout[1];
    let abilities_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(0), // Ability 1
            Constraint::Min(0), // Ability 2
            Constraint::Min(0), // Ability 3
        ])
        .split(abilities_rect);
    let ability1_rect = abilities_layout[0];
    let ability1 = &class_data.abilities[0];
    let ability1_block = Block::default()
            .title(ability1.name.clone().bold());
    let ability1_inner = ability1_block.inner(ability1_rect);
    frame.render_widget(Text::from(
        str_to_lines(ability1.description.as_str(), MAX_DESCRIPTION_LENGTH as usize)
        ), 
        ability1_inner
    );
    frame.render_widget(ability1_block, ability1_rect);

    let passive1_rect = abilities_layout[1];
    let passive1 = &class_data.passives[0];
    let passive1_block = Block::bordered()
        .borders(Borders::LEFT | Borders::RIGHT)
        .title(passive1.name.clone().bold());
    let passive1_inner = passive1_block.inner(passive1_rect);
    frame.render_widget(Text::from(
        str_to_lines(passive1.description.as_str(), MAX_DESCRIPTION_LENGTH as usize)
        ), 
        passive1_inner
    );
    frame.render_widget(passive1_block, passive1_rect);

    let passive2_rect = abilities_layout[2];
    let passive2 = &class_data.passives[1];
    let passive2_block =  Block::default()
            .title(passive2.name.clone().bold());
    let passive2_inner = passive2_block.inner(passive2_rect);
    frame.render_widget(Text::from(
        str_to_lines(passive2.description.as_str(), MAX_DESCRIPTION_LENGTH as usize)
    ), passive2_inner);
    frame.render_widget(passive2_block, passive2_rect);
}

pub const ATTRIBUTE_ALLOCATION_BUTTON_COUNT_X: u16 = 4;
pub const ATTRIBUTE_ALLOCATION_BUTTON_COUNT_Y: u16 = 3;
pub const STR_ATTRIBUTE_MINUS_CURSOR: Vector2i = Vector2i::new(0, 0);
pub const DEX_ATTRIBUTE_MINUS_CURSOR: Vector2i = Vector2i::new(0, 1);
pub const CON_ATTRIBUTE_MINUS_CURSOR: Vector2i = Vector2i::new(0, 2);
pub const INT_ATTRIBUTE_MINUS_CURSOR: Vector2i = Vector2i::new(2, 0);
pub const WIS_ATTRIBUTE_MINUS_CURSOR: Vector2i = Vector2i::new(2, 1);
pub const CHA_ATTRIBUTE_MINUS_CURSOR: Vector2i = Vector2i::new(2, 2);
pub const STR_ATTRIBUTE_PLUS_CURSOR: Vector2i = Vector2i::new(1, 0);
pub const DEX_ATTRIBUTE_PLUS_CURSOR: Vector2i = Vector2i::new(1, 1);
pub const CON_ATTRIBUTE_PLUS_CURSOR: Vector2i = Vector2i::new(1, 2);
pub const INT_ATTRIBUTE_PLUS_CURSOR: Vector2i = Vector2i::new(3, 0);
pub const WIS_ATTRIBUTE_PLUS_CURSOR: Vector2i = Vector2i::new(3, 1);
pub const CHA_ATTRIBUTE_PLUS_CURSOR: Vector2i = Vector2i::new(3, 2);

pub fn attribute_allocation(frame: &mut Frame, app: &mut App, outer_area: Rect) {
    let player = app.player.as_mut().unwrap();
    let title_block = Block::bordered()
        .title(Line::from("Attribute Allocation").centered())
        .border_set(border::THICK)
        .borders(Borders::TOP);

    let _r = title_block.inner(outer_area);
    frame.render_widget(title_block, outer_area);
    let outer_area = _r;
    let outer_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(1)])
        .split(outer_area);

    frame.render_widget(
        Line::from(format!(
            "Points left: {}",
            player.unallocated_attribute_points
        )),
        outer_layout[1],
    );

    let inner_area = outer_layout[0];
    let inner_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(0), // STR, DEX, CON
            Constraint::Min(0), // INT, WIS, CHA
        ])
        .split(inner_area);

    let left_attributes_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // STR
            Constraint::Length(1), // DEX
            Constraint::Length(1), // CON
        ])
        .split(inner_layout[0]);

    let right_attributes_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // INT
            Constraint::Length(1), // WIS
            Constraint::Length(1), // CHA
        ])
        .split(inner_layout[1]);

    let attribute_section = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(5), // For the attribute labels
            Constraint::Length(1), // For -
            Constraint::Length(4), // For the attribute values
            Constraint::Length(1), // For +
        ]);

    let str_section = attribute_section.clone().split(left_attributes_layout[0]);
    frame.render_widget(Line::from("STR: ").centered(), str_section[0]);
    let mut subtract_button = Line::from("-");
    if app.button_selected == STR_ATTRIBUTE_MINUS_CURSOR {
        // Highlight the subtract button for STR
        subtract_button = subtract_button.green().bold();
    }
    frame.render_widget(&subtract_button, str_section[1]);
    frame.render_widget(
        Line::from(format!(" {:02} ", player.attributes.strength)),
        str_section[2],
    );
    let mut add_button = Line::from("+");
    if app.button_selected == STR_ATTRIBUTE_PLUS_CURSOR {
        // Highlight the add button for STR
        add_button = add_button.green().bold();
    }
    frame.render_widget(&add_button, str_section[3]);

    let dex_section = attribute_section.clone().split(left_attributes_layout[1]);
    frame.render_widget(Line::from("DEX: ").centered(), dex_section[0]);
    let mut subtract_button = Line::from("-");
    if app.button_selected == DEX_ATTRIBUTE_MINUS_CURSOR {
        // Highlight the subtract button for DEX
        subtract_button = subtract_button.green().bold();
    }
    frame.render_widget(&subtract_button, dex_section[1]);
    frame.render_widget(
        Line::from(format!(" {:02} ", player.attributes.dexterity)),
        dex_section[2],
    );
    let mut add_button = Line::from("+");
    if app.button_selected == DEX_ATTRIBUTE_PLUS_CURSOR {
        // Highlight the add button for DEX
        add_button = add_button.green().bold();
    }
    frame.render_widget(&add_button, dex_section[3]);

    let con_section = attribute_section.clone().split(left_attributes_layout[2]);
    frame.render_widget(Line::from("CON: ").centered(), con_section[0]);
    let mut subtract_button = Line::from("-");
    if app.button_selected == CON_ATTRIBUTE_MINUS_CURSOR {
        // Highlight the subtract button for CON
        subtract_button = subtract_button.green().bold();
    }
    frame.render_widget(&subtract_button, con_section[1]);
    frame.render_widget(
        Line::from(format!(" {:02} ", player.attributes.constitution)),
        con_section[2],
    );
    let mut add_button = Line::from("+");
    if app.button_selected == CON_ATTRIBUTE_PLUS_CURSOR {
        // Highlight the add button for CON
        add_button = add_button.green().bold();
    }
    frame.render_widget(&add_button, con_section[3]);

    let int_section = attribute_section.clone().split(right_attributes_layout[0]);
    frame.render_widget(Line::from("INT: ").centered(), int_section[0]);
    let mut subtract_button = Line::from("-");
    if app.button_selected == INT_ATTRIBUTE_MINUS_CURSOR {
        // Highlight the subtract button for INT
        subtract_button = subtract_button.green().bold();
    }
    frame.render_widget(&subtract_button, int_section[1]);
    frame.render_widget(
        Line::from(format!(" {:02} ", player.attributes.intelligence)),
        int_section[2],
    );
    let mut add_button = Line::from("+");
    if app.button_selected == INT_ATTRIBUTE_PLUS_CURSOR {
        // Highlight the add button for INT
        add_button = add_button.green().bold();
    }
    frame.render_widget(&add_button, int_section[3]);

    let wis_section = attribute_section.clone().split(right_attributes_layout[1]);
    frame.render_widget(Line::from("WIS: ").centered(), wis_section[0]);
    let mut subtract_button = Line::from("-");
    if app.button_selected == WIS_ATTRIBUTE_MINUS_CURSOR {
        // Highlight the subtract button for WIS
        subtract_button = subtract_button.green().bold();
    }
    frame.render_widget(&subtract_button, wis_section[1]);
    frame.render_widget(
        Line::from(format!(" {:02} ", player.attributes.wisdom)),
        wis_section[2],
    );
    let mut add_button = Line::from("+");
    if app.button_selected == WIS_ATTRIBUTE_PLUS_CURSOR {
        // Highlight the add button for WIS
        add_button = add_button.green().bold();
    }
    frame.render_widget(&add_button, wis_section[3]);

    let cha_section = attribute_section.clone().split(right_attributes_layout[2]);
    frame.render_widget(Line::from("CHA: ").centered(), cha_section[0]);
    let mut subtract_button = Line::from("-");
    if app.button_selected == CHA_ATTRIBUTE_MINUS_CURSOR {
        // Highlight the subtract button for CHA
        subtract_button = subtract_button.green().bold();
    }
    frame.render_widget(&subtract_button, cha_section[1]);
    frame.render_widget(
        Line::from(format!(" {:02} ", player.attributes.charisma)),
        cha_section[2],
    );
    let mut add_button = Line::from("+");
    if app.button_selected == CHA_ATTRIBUTE_PLUS_CURSOR {
        // Highlight the add button for CHA
        add_button = add_button.green().bold();
    }
    frame.render_widget(&add_button, cha_section[3]);

    // frame.render_widget(Line::from(format!("cursor: {:?}", app.button_selected)), right_attributes_layout[0]);
}

pub fn battle(frame: &mut Frame, app: &mut App, outer_area: Rect) {
    let title_block = Block::bordered()
        .title(Line::from("Battle").centered())
        .border_set(border::THICK)
        .borders(Borders::TOP);

    let inner_area = title_block.inner(outer_area);
    frame.render_widget(title_block, outer_area);
    let inner_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0), 
            Constraint::Length(1)
            ])
        .split(inner_area);

    frame.render_widget(
        Line::from("This is where the battle will take place.").centered(),
        inner_layout[0],
    );
}

/// helper function to create a centered rect using up certain percentage of the available rect `r`
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    // Cut the given rectangle into three vertical pieces
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    // Then cut the middle vertical piece into three width-wise pieces
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1] // Return the middle chunk
}

#[derive(Debug, Clone, Eq)]
pub struct Button {
    text_: String,
    pub text_is_inner: bool,
    pub is_highlighted_: bool,
    pub coords: Vector2i,
}

impl Button {
    pub fn new(text: &str, x: i32, y: i32, text_is_inner: bool) -> Self {
        Self {
            text_: text.to_string(),
            is_highlighted_: false,
            text_is_inner: text_is_inner,
            coords: Vector2i {
                x: x as i32,
                y: y as i32,
            },
        }
    }

    pub fn text(&mut self, text: &str) {
        self.text_ = text.to_string();
    }
}

impl PartialEq for Button {
    fn eq(&self, other: &Self) -> bool {
        self.text_ == other.text_
    }

    fn ne(&self, other: &Self) -> bool {
        self.text_ != other.text_
    }
}

impl Widget for &Button {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut button_block = Block::bordered()
            .title(Line::from(self.text_.as_str()).centered())
            .border_set(border::THICK);
        if self.is_highlighted_ {
            button_block = button_block.border_style(Style::default().green());
        }

        button_block.render(area, buf);
    }
}

fn str_to_lines(s: &str, max_line_length: usize) -> Vec<Line> {
    s.chars()
        .collect::<Vec<char>>()
        .chunks(max_line_length)
        .map(|c| Line::from(c.iter().collect::<String>()))
        .collect::<Vec<Line>>()
}