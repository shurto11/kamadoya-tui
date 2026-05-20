use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

use crate::app::{App, Screen};

pub enum Action {
    None,
    Quit,
    AddHistory,
    DeleteHistory,
    Reload,
    ToggleScreen,
}

pub fn handle_events(app: &mut App) -> std::io::Result<Action> {
    if event::poll(Duration::from_millis(100))? {
        if let Event::Key(key) = event::read()? {
            return Ok(handle_key(app, key));
        }
    }
    Ok(Action::None)
}

fn handle_key(app: &mut App, key: KeyEvent) -> Action {
    // Ctrl+C always quits
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return Action::Quit;
    }

    match key.code {
        KeyCode::Char('q') => Action::Quit,
        KeyCode::Char('h') | KeyCode::Left => {
            app.move_left();
            Action::None
        }
        KeyCode::Char('l') | KeyCode::Right => {
            app.move_right();
            Action::None
        }
        KeyCode::Char('j') | KeyCode::Down => {
            app.move_down();
            Action::None
        }
        KeyCode::Char('k') | KeyCode::Up => {
            app.move_up();
            Action::None
        }
        KeyCode::Char('g') => {
            app.go_top();
            Action::None
        }
        KeyCode::Char('G') => {
            app.go_bottom();
            Action::None
        }
        KeyCode::Tab => {
            app.toggle_screen();
            Action::ToggleScreen
        }
        KeyCode::Enter => {
            if app.screen == Screen::Products {
                Action::AddHistory
            } else {
                Action::None
            }
        }
        KeyCode::Char('d') => {
            if app.screen == Screen::History {
                Action::DeleteHistory
            } else {
                Action::None
            }
        }
        KeyCode::Char('r') => {
            if app.screen == Screen::Products {
                Action::Reload
            } else {
                Action::None
            }
        }
        _ => Action::None,
    }
}
