mod app;
mod db;
mod keybinds;
mod scraper;
mod ui;

use std::io;

use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use app::App;
use keybinds::{handle_events, Action};

const MENU_URL: &str = "https://www.honkekamadoya.co.jp/menu/";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Initialize app
    let mut app = App::new();

    // Open database
    let conn = db::open_db()?;

    // Load initial data
    app.loading = true;
    terminal.draw(|f| ui::draw(f, &app))?;

    // Fetch products
    match scraper::fetch_products(MENU_URL) {
        Ok(mut products) => {
            // Download images
            scraper::load_product_images(&mut products);
            app.products = products;
        }
        Err(e) => {
            app.status_message = Some(format!("読み込みエラー: {}", e));
        }
    }
    app.loading = false;

    // Load history
    app.history = db::get_history(&conn).unwrap_or_default();

    // Main loop
    loop {
        terminal.draw(|f| ui::draw(f, &app))?;

        match handle_events(&mut app)? {
            Action::Quit => break,
            Action::AddHistory => {
                if let Some(product) = app.selected_product() {
                    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
                    let name = product.name.clone();
                    let price = product.price;
                    if db::add_history(&conn, &today, &name, price).is_ok() {
                        app.status_message =
                            Some(format!("✓ {} を履歴に追加しました", name));
                        app.history = db::get_history(&conn).unwrap_or_default();
                    }
                }
            }
            Action::DeleteHistory => {
                if let Some(entry) = app.selected_history_entry() {
                    let id = entry.id;
                    let name = entry.product_name.clone();
                    if db::delete_history(&conn, id).is_ok() {
                        app.status_message = Some(format!("✓ {} を削除しました", name));
                        app.history = db::get_history(&conn).unwrap_or_default();
                        if app.history_selected > 0
                            && app.history_selected >= app.history.len()
                        {
                            app.history_selected = app.history.len().saturating_sub(1);
                        }
                    }
                }
            }
            Action::Reload => {
                app.loading = true;
                app.status_message = Some("再読み込み中...".to_string());
                terminal.draw(|f| ui::draw(f, &app))?;

                match scraper::fetch_products(MENU_URL) {
                    Ok(mut products) => {
                        scraper::load_product_images(&mut products);
                        app.products = products;
                        app.selected = 0;
                        app.status_message =
                            Some(format!("✓ {} 件の商品を読み込みました", app.products.len()));
                    }
                    Err(e) => {
                        app.status_message = Some(format!("読み込みエラー: {}", e));
                    }
                }
                app.loading = false;
            }
            Action::ToggleScreen => {
                // Refresh history when switching to history screen
                app.history = db::get_history(&conn).unwrap_or_default();
            }
            Action::None => {}
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}
