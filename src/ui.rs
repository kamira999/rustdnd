use ratatui::{
    Frame, buffer::Buffer, layout::{Constraint, Direction, Layout, Margin, Rect}, style::{Style, Stylize}, symbols::border, text::{Line, Text}, widgets::{Block, Borders, Paragraph, Widget},
};

use crate::app::App;

const MAIN_MENU_BOTTOM_BAR_HEIGHT: u16 = 1;
const MAIN_MENU_TOP_BAR_HEIGHT: u16 = 1;
const MAIN_MENU_BUTTONS: u16 = 4;
const BUTTON_HEIGHT: u16 = 1;

pub fn main_menu(frame: &mut Frame, app: &mut App) {
    // Implement the main menu drawing logic here
    let window_title = Line::from("Terminal DnD").bold();
    let window_block = Block::bordered()
        .title(window_title.centered()) 
        .border_set(border::THICK);
    let window_area = frame.area();

    let outer_area = window_block.inner(window_area);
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
        .border_style(Style::default().red())
        .border_set(border::PLAIN);
    
    let instructions = Line::from(vec![
        " Left Right Up & Down - navigate | Enter - select | q - exit ".into()
    ]);

    let inner_area = outer_block.inner(outer_layout[1]);
    let inner_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(BUTTON_HEIGHT)
        ])
        .split(inner_area);
    
    // Render buttons and partial button logic
    app.current_buttons_count = MAIN_MENU_BUTTONS as i32;
    let button_constraints = {
        let mut vec = Vec::new();
        for _ in 0..MAIN_MENU_BUTTONS{
            vec.push(Constraint::Min(0));
        }
        vec
    };

    let button_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(button_constraints)
            .split(inner_layout[1]);
    
    //Render 'window'
    frame.render_widget(window_block, frame.area());
    // frame.render_widget(inner_block, inner_area);
    
    //Render mainmenu outer
    frame.render_widget(menu_title.centered(), outer_layout[0]);
    frame.render_widget(outer_block, outer_layout[1]);
    frame.render_widget(instructions.centered(), outer_layout[2]);
    
    frame.render_widget(Line::from(vec!["Selected button: ".to_string().into(), app.button_selected.x.to_string().into()]), inner_layout[0]);

    //render buttons
    let mut play_button = Button::new("Play",  0);
    if app.button_selected.x == play_button.index_ as i32{
        play_button.is_highlighted_ = true;
    } 
    frame.render_widget(&play_button, button_layout[play_button.index_]);

    let mut settings_button = Button::new("Settings",  1);
    if app.button_selected.x == settings_button.index_ as i32{
        settings_button.is_highlighted_ = true;
    } 
    frame.render_widget(&settings_button, button_layout[settings_button.index_]);

    let mut char_creator_button = Button::new("Create Character", 2);
    if app.button_selected.x == char_creator_button.index_ as i32 {
        char_creator_button.is_highlighted_ = true;
    }
    frame.render_widget(&char_creator_button, button_layout[char_creator_button.index_]);

    

    let mut help_button = Button::new("Help", 3);
    if app.button_selected.x == help_button.index_ as i32 {
        help_button.is_highlighted_ = true;
    }
    frame.render_widget(&help_button, button_layout[help_button.index_]);
    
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
pub struct Button{
    text_: String,
    pub is_highlighted_: bool,
    index_: usize,
}

impl Button{
    pub fn new(text: &str, index: usize) -> Self{
        Self { 
            text_: text.to_string(), 
            is_highlighted_ : false,
            index_: index,
        }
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

impl Widget for &Button{
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut button_block = Block::bordered()
            .title(Line::from(self.text_.as_str()).centered())
            .border_set(border::THICK);
        if self.is_highlighted_ 
        {
            button_block = button_block.border_style(Style::default().green());
        }

        button_block.render(area, buf);
    }
}

