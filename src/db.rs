use rusqlite::{Connection, Result};
use std::path::PathBuf;

#[derive(Clone)]
pub struct HistoryEntry {
    pub id: i64,
    pub date: String,
    pub product_name: String,
    pub price: u32,
}

fn db_path() -> PathBuf {
    let data_dir = dirs_data_local().join("kamadoya-tui");
    std::fs::create_dir_all(&data_dir).ok();
    data_dir.join("history.db")
}

fn dirs_data_local() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        PathBuf::from(xdg)
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".local").join("share")
    } else {
        PathBuf::from(".")
    }
}

pub fn open_db() -> Result<Connection> {
    let path = db_path();
    let conn = Connection::open(path)?;
    init_db(&conn)?;
    Ok(conn)
}

fn init_db(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date TEXT NOT NULL,
            product_name TEXT NOT NULL,
            price INTEGER NOT NULL
        )",
        [],
    )?;
    Ok(())
}

pub fn add_history(conn: &Connection, date: &str, product_name: &str, price: u32) -> Result<()> {
    conn.execute(
        "INSERT INTO history (date, product_name, price) VALUES (?1, ?2, ?3)",
        rusqlite::params![date, product_name, price],
    )?;
    Ok(())
}

pub fn get_history(conn: &Connection) -> Result<Vec<HistoryEntry>> {
    let mut stmt = conn.prepare("SELECT id, date, product_name, price FROM history ORDER BY id DESC")?;
    let entries = stmt.query_map([], |row| {
        Ok(HistoryEntry {
            id: row.get(0)?,
            date: row.get(1)?,
            product_name: row.get(2)?,
            price: row.get(3)?,
        })
    })?;
    entries.collect()
}

pub fn delete_history(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM history WHERE id = ?1", rusqlite::params![id])?;
    Ok(())
}
