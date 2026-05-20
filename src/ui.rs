use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

use crate::app::{App, Screen};

pub fn draw(f: &mut Frame, app: &App) {
    match app.screen {
        Screen::Products => draw_products(f, app),
        Screen::History => draw_history(f, app),
    }
}

fn draw_products(f: &mut Frame, app: &App) {
    let area = f.area();

    // Main layout: title, content, status bar
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Title + category
            Constraint::Min(10),  // Products grid
            Constraint::Length(3), // Keybinds help
        ])
        .split(area);

    // Title
    let title = Paragraph::new(Line::from(vec![
        Span::styled(
            " かまどやTUI ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(
            format!(" {} 件の商品 ", app.products.len()),
            Style::default().fg(Color::Cyan),
        ),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // Product grid
    if app.products.is_empty() {
        let msg = if app.loading {
            "読み込み中..."
        } else {
            "商品がありません"
        };
        let loading = Paragraph::new(msg)
            .style(Style::default().fg(Color::Gray))
            .block(Block::default().borders(Borders::ALL).title("商品一覧"));
        f.render_widget(loading, chunks[1]);
    } else {
        draw_product_grid(f, app, chunks[1]);
    }

    // Keybinds help
    let help = Paragraph::new(Line::from(vec![
        Span::styled(" h/l ", Style::default().fg(Color::Yellow)),
        Span::raw("左右  "),
        Span::styled(" j/k ", Style::default().fg(Color::Yellow)),
        Span::raw("上下  "),
        Span::styled(" Enter ", Style::default().fg(Color::Yellow)),
        Span::raw("履歴に追加  "),
        Span::styled(" Tab ", Style::default().fg(Color::Yellow)),
        Span::raw("履歴画面  "),
        Span::styled(" r ", Style::default().fg(Color::Yellow)),
        Span::raw("再読込  "),
        Span::styled(" q ", Style::default().fg(Color::Yellow)),
        Span::raw("終了"),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(help, chunks[2]);

    // Status message overlay
    if let Some(ref msg) = app.status_message {
        let status = Paragraph::new(msg.as_str())
            .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD));
        // Render at bottom of the product grid area
        let status_area = Rect {
            x: chunks[1].x + 1,
            y: chunks[1].y + chunks[1].height.saturating_sub(2),
            width: chunks[1].width.saturating_sub(2),
            height: 1,
        };
        f.render_widget(status, status_area);
    }
}

fn draw_product_grid(f: &mut Frame, app: &App, area: Rect) {
    let cols = app.columns;
    let col_width = area.width / cols as u16;
    let card_height = 12u16; // Height for each product card (image + text)

    let block = Block::default().borders(Borders::ALL).title("商品一覧");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let rows = (app.products.len() + cols - 1) / cols;
    let selected_row = app.selected / cols;

    // Calculate scroll offset
    let visible_rows = (inner.height / card_height) as usize;
    let scroll_offset = if visible_rows == 0 {
        0
    } else if selected_row >= visible_rows {
        selected_row - visible_rows + 1
    } else {
        0
    };

    for row in 0..rows {
        if row < scroll_offset {
            continue;
        }
        let visual_row = row - scroll_offset;
        let y = inner.y + (visual_row as u16) * card_height;
        if y + card_height > inner.y + inner.height {
            break;
        }

        for col in 0..cols {
            let idx = row * cols + col;
            if idx >= app.products.len() {
                break;
            }
            let product = &app.products[idx];
            let x = inner.x + (col as u16) * col_width;
            let w = col_width.min(inner.x + inner.width - x);

            let is_selected = idx == app.selected;
            let card_area = Rect::new(x, y, w, card_height);

            draw_product_card(f, product, card_area, is_selected);
        }
    }
}

fn draw_product_card(
    f: &mut Frame,
    product: &crate::scraper::Product,
    area: Rect,
    is_selected: bool,
) {
    let border_style = if is_selected {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style);
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.height < 3 || inner.width < 4 {
        return;
    }

    // Layout: ASCII art on top, name and price at bottom
    let text_height = 2u16;
    let art_height = inner.height.saturating_sub(text_height);

    // Render colored ASCII art
    if art_height > 0 {
        let art_area = Rect::new(inner.x, inner.y, inner.width, art_height);
        if let Some(ref art_lines) = product.ascii_art {
            let lines: Vec<Line> = art_lines
                .iter()
                .take(art_height as usize)
                .map(|row| {
                    let spans: Vec<Span> = row
                        .iter()
                        .take(inner.width as usize)
                        .map(|cc| {
                            Span::styled(
                                cc.ch.to_string(),
                                Style::default().fg(Color::Rgb(cc.r, cc.g, cc.b)),
                            )
                        })
                        .collect();
                    Line::from(spans)
                })
                .collect();
            let art = Paragraph::new(lines);
            f.render_widget(art, art_area);
        }
    }

    // Product name
    let name_area = Rect::new(inner.x, inner.y + art_height, inner.width, 1);
    let name_style = if is_selected {
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let name = Paragraph::new(product.name.as_str())
        .style(name_style)
        .wrap(Wrap { trim: true });
    f.render_widget(name, name_area);

    // Price
    let price_area = Rect::new(inner.x, inner.y + art_height + 1, inner.width, 1);
    let price_text = format!("{}円（税込）", product.price);
    let price = Paragraph::new(price_text).style(Style::default().fg(Color::Green));
    f.render_widget(price, price_area);
}

fn draw_history(f: &mut Frame, app: &App) {
    let area = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Title
            Constraint::Min(5),   // Table
            Constraint::Length(3), // Help
        ])
        .split(area);

    // Title
    let title = Paragraph::new(Line::from(vec![
        Span::styled(
            " 食べた履歴 ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(
            format!(" {} 件 ", app.history.len()),
            Style::default().fg(Color::Cyan),
        ),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // History table
    let header = Row::new(vec![
        Cell::from("日付").style(Style::default().fg(Color::Cyan)),
        Cell::from("商品名").style(Style::default().fg(Color::Cyan)),
        Cell::from("料金").style(Style::default().fg(Color::Cyan)),
    ])
    .height(1);

    let rows: Vec<Row> = app
        .history
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let style = if i == app.history_selected {
                Style::default()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            Row::new(vec![
                Cell::from(entry.date.as_str()),
                Cell::from(entry.product_name.as_str()),
                Cell::from(format!("{}円", entry.price)),
            ])
            .style(style)
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(12),
            Constraint::Min(20),
            Constraint::Length(10),
        ],
    )
    .header(header)
    .block(Block::default().borders(Borders::ALL).title("履歴"));

    f.render_widget(table, chunks[1]);

    // Status message
    if let Some(ref msg) = app.status_message {
        let status = Paragraph::new(msg.as_str())
            .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD));
        let status_area = Rect {
            x: chunks[1].x + 1,
            y: chunks[1].y + chunks[1].height.saturating_sub(2),
            width: chunks[1].width.saturating_sub(2),
            height: 1,
        };
        f.render_widget(status, status_area);
    }

    // Help
    let help = Paragraph::new(Line::from(vec![
        Span::styled(" j/k ", Style::default().fg(Color::Yellow)),
        Span::raw("上下移動  "),
        Span::styled(" d ", Style::default().fg(Color::Yellow)),
        Span::raw("削除  "),
        Span::styled(" Tab ", Style::default().fg(Color::Yellow)),
        Span::raw("商品一覧  "),
        Span::styled(" q ", Style::default().fg(Color::Yellow)),
        Span::raw("終了"),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(help, chunks[2]);
}
