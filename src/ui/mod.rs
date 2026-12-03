use ratatui::layout::{Constraint, Layout};
use ratatui::prelude::Alignment;
use ratatui::style::{Color, Style};
use ratatui::text::Span;
use ratatui::widgets::{Block, BorderType, Padding};
use ratatui::{Frame, widgets::Paragraph};

use crate::app::App;
use crate::login::Login;

pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 10;

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let message = format!(
            "Terminal too small ({}x{}).\nApp needs at least {MIN_WIDTH}x{MIN_HEIGHT}.",
            area.width, area.height
        );
        frame.render_widget(Paragraph::new(message).alignment(Alignment::Center), area);
        return;
    }

    let [header, body, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(3),
    ])
    .areas(area);

    let title = Span::styled("SmartCampus", Style::new().fg(Color::Cyan).bold());
    // first call of title is to add '-' in border. Dump but I like this design more.
    let b = Block::bordered()
        .border_type(BorderType::Rounded)
        .padding(Padding::symmetric(1, 0));
    let p = Paragraph::new("Smart Campus").block(b.clone());
    frame.render_widget(p, header);
    let p = Paragraph::new("Help message").block(b);
    frame.render_widget(p, footer);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().magenta())
        .padding(Padding::symmetric(1, 0));
    let inner = block.inner(body);
    frame.render_widget(block, body);
    match app.mode {
        crate::app::Mode::LOGIN => Login::render(frame, inner, &app),
    }
}
