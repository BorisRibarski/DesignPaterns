use ratatui::layout::{Alignment, Constraint, Direction, Rect};
use ratatui::prelude::Stylize;
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, Borders, Padding, Paragraph};
use ratatui::{Frame, layout::Layout};

use crate::app::{Access, App};

pub struct Login {}

impl Login {
    pub fn render(frame: &mut Frame, area: Rect, app: &App) {
        let [_, center, _] = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(vec![
                Constraint::Min(0),
                Constraint::Length(30),
                Constraint::Min(0),
            ])
            .areas(area);
        let [_, top, _, bot, _] = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![
                Constraint::Min(0),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(0),
            ])
            .areas(center);
        let top_block = Login::default_block("username");
        let bot_block = Login::default_block("password");

        let fun = |access: &Access| -> Style {
            match access {
                Access::Approved => Style::new().green(),
                Access::Unknown => Style::new().white(),
                Access::Denied => Style::new().red(),
            }
        };

        let top_p = Paragraph::new(app.credentials.username.clone())
            .block(top_block.border_style(fun(&app.access)));
        let bot_p = Paragraph::new("*".repeat(app.credentials.password.len()))
            .block(bot_block.border_style(fun(&app.access)));
        frame.render_widget(top_p, top);
        frame.render_widget(bot_p, bot);
    }
    fn default_block<'a>(title: impl Into<Line<'a>>) -> Block<'a> {
        Block::new()
            .title("")
            .title(title)
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::new().cyan())
            .padding(Padding::symmetric(1, 0))
    }
}
