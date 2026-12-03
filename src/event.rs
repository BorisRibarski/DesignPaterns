use std::sync::mpsc::Sender;
use std::thread;

use ratatui::crossterm::event::{self, Event as TermEvent, KeyEvent, KeyEventKind};

pub enum Event {
    Key(KeyEvent),
    Resize,
    Notice(String),
}

pub fn spawn_input(tx: Sender<Event>) {
    thread::spawn(move || {
        loop {
            let event = match event::read() {
                Ok(TermEvent::Key(key)) if key.kind != KeyEventKind::Release => Event::Key(key),
                Ok(TermEvent::Resize(..)) => Event::Resize,
                Ok(_) => continue,
                Err(_) => break,
            };
            if tx.send(event).is_err() {
                break;
            }
        }
    });
}
