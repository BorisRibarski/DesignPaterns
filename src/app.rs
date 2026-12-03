use std::{cell::BorrowMutError, time::Instant};

use crate::event::Event;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Clone)]
pub enum Mode {
    LOGIN,
}

#[derive(Default, PartialEq)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

pub enum Access {
    Approved,
    Unknown,
    Denied,
}

pub struct App {
    pub credentials: Credentials,
    pub access: Access,
    pub mode: Mode,
    pub is_username: bool,
    pub should_quit: bool,
    pub message: String,
    notice: Option<(String, Instant)>,
}

impl App {
    pub fn new() -> App {
        App {
            credentials: Credentials::default(),
            access: Access::Unknown,
            mode: Mode::LOGIN,
            is_username: true,
            should_quit: false,
            message: "".to_string(),
            notice: None,
        }
    }
    pub fn handle_event(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.on_key(key),
            Event::Resize => {}
            Event::Notice(message) => self.notice = Some((message, Instant::now())),
        }
    }
    fn on_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }
        match self.mode.clone() {
            Mode::LOGIN => self.on_key_login(key.code),
        }
    }
    fn on_key_login(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => self.should_quit = true,
            KeyCode::Tab => self.is_username = !self.is_username,
            KeyCode::Char(c) => {
                self.selected_credential().push(c);
                self.access = Access::Unknown;
            }
            KeyCode::Backspace => {
                self.selected_credential().pop();
                self.access = Access::Unknown;
            }
            KeyCode::Enter => self.update_access(),
            _ => {}
        }
    }
    fn selected_credential(&mut self) -> &mut String {
        if self.is_username {
            &mut self.credentials.username
        } else {
            &mut self.credentials.password
        }
    }
    fn update_access(&mut self) {
        let approved = Credentials {
            username: "RibchoRibarski".to_string(),
            password: "password".to_string(),
        };
        if self.credentials == approved {
            self.access = Access::Approved
        } else {
            self.access = Access::Denied
        }
    }
}
