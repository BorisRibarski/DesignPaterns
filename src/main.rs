use std::sync::mpsc;

use color_eyre::Result;
use ratatui::DefaultTerminal;

use crate::app::App;

mod app;
mod event;
mod login;
mod ui;

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal) -> Result<()> {
    let (event_tx, event_rx) = mpsc::channel();

    event::spawn_input(event_tx);

    let mut app = App::new();
    while !app.should_quit {
        terminal.draw(|frame| ui::render(frame, &mut app))?;

        let Ok(first) = event_rx.recv() else { break };
        app.handle_event(first);
        while let Ok(next) = event_rx.try_recv() {
            app.handle_event(next);
        }
    }
    Ok(())
}
