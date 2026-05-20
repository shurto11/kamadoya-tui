use crate::db::HistoryEntry;
use crate::scraper::Product;

#[derive(PartialEq)]
pub enum Screen {
    Products,
    History,
}

pub struct App {
    pub screen: Screen,
    pub products: Vec<Product>,
    pub history: Vec<HistoryEntry>,
    pub selected: usize,
    pub history_selected: usize,
    pub columns: usize,
    pub loading: bool,
    pub status_message: Option<String>,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Products,
            products: Vec::new(),
            history: Vec::new(),
            selected: 0,
            history_selected: 0,
            columns: 3,
            loading: false,
            status_message: None,
            should_quit: false,
        }
    }

    pub fn move_left(&mut self) {
        if self.screen == Screen::Products && self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn move_right(&mut self) {
        if self.screen == Screen::Products && !self.products.is_empty() {
            if self.selected < self.products.len() - 1 {
                self.selected += 1;
            }
        }
    }

    pub fn move_up(&mut self) {
        match self.screen {
            Screen::Products => {
                if self.selected >= self.columns {
                    self.selected -= self.columns;
                }
            }
            Screen::History => {
                if self.history_selected > 0 {
                    self.history_selected -= 1;
                }
            }
        }
    }

    pub fn move_down(&mut self) {
        match self.screen {
            Screen::Products => {
                let next = self.selected + self.columns;
                if next < self.products.len() {
                    self.selected = next;
                }
            }
            Screen::History => {
                if !self.history.is_empty() && self.history_selected < self.history.len() - 1 {
                    self.history_selected += 1;
                }
            }
        }
    }

    pub fn go_top(&mut self) {
        match self.screen {
            Screen::Products => self.selected = 0,
            Screen::History => self.history_selected = 0,
        }
    }

    pub fn go_bottom(&mut self) {
        match self.screen {
            Screen::Products => {
                if !self.products.is_empty() {
                    self.selected = self.products.len() - 1;
                }
            }
            Screen::History => {
                if !self.history.is_empty() {
                    self.history_selected = self.history.len() - 1;
                }
            }
        }
    }

    pub fn toggle_screen(&mut self) {
        self.screen = match self.screen {
            Screen::Products => Screen::History,
            Screen::History => Screen::Products,
        };
    }

    pub fn selected_product(&self) -> Option<&Product> {
        self.products.get(self.selected)
    }

    pub fn selected_history_entry(&self) -> Option<&HistoryEntry> {
        self.history.get(self.history_selected)
    }
}
