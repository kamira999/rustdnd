use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Stylize, Style},
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Borders, Paragraph, Widget},
};

use crate::app::CurrentScreen;

pub struct Ui {}

// impl Ui{
//     pub fn new() -> Self {
//         Self {
//         }
//     }

//     pub fn main_menu(frame){

//     }

//     pub fn draw(&self, frame: &mut Frame) {
//         // Implement the drawing logic for the UI here
//         frame.render_widget(self, frame.area());
//     }
// }

impl Widget for &Ui {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // Implement the rendering logic for the UI here

        let window_title = Line::from("Terminal DnD").bold();

        let instructions = Line::from(vec![" Quit ".into(), "<Q>".blue().bold()]);

        let outer_block = Block::bordered()
            .title(window_title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);

        Paragraph::new(Text::from(""))
            .centered()
            .block(outer_block)
            .render(area, buf);

        // let inner_block = Block::new().title(title);
        // block.render(area, buf);
    }
}

pub fn main_menu(frame: &mut Frame) {
    // Implement the main menu drawing logic here
    let window_title = Line::from("Terminal DnD").bold();

    let outer_block = Block::bordered()
        .title(window_title.centered()) 
        .border_set(border::THICK);
        // .render(frame.area(), &mut frame.buffer_mut());

    let menu_title = Line::from("Main Menu").bold();

    let inner_block = Block::bordered()
        .title(menu_title.centered())
        .border_style(Style::default().red())
        .border_set(border::THICK);
        // .render(frame.area().clamp(outer_block), &mut frame.buffer_mut());

    let outer_layout = Layout::default()
        .constraints([
            Constraint::Fill(1),
        ])
        .split(frame.area());
    // let inner_layout = Layout::default()
    //     .direction(Direction::Vertical)
    //     .constraints([
    //         Constraint::Length(3),
    //         Constraint::Min(0),
    //         Constraint::Length(3)
    //     ])
    //     .split(outer_layout[1]);

    frame.render_widget(outer_block, frame.area());

    frame.render_widget(inner_block, outer_layout[0]);

    // let chunks = Layout::default()
    //     .direction(Direction::Vertical)
    //     .constraints([
    //         Constraint::Length(3),
    //         Constraint::Min(0),
    //         Constraint::Length(3),
    //     ])
    //     .split(frame.area());

    // let title_block = Block::default()
    //     .borders(Borders::ALL)
    //     .style(Style::default());

    // frame.render_widget(title_block, chunks[0]);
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
