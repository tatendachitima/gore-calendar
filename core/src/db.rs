//! SQLite schema + connection setup. See DESIGN AND IMPLEMENTATION PLAN.md §4.
//!
//! Matches the design doc's schema exactly -- if you change one, change the
//! other. `open()` is what every crate (CLI, Tauri commands, MCP server, the
//! Obsidian watcher's own connection) should call; it turns on WAL mode so
//! the async MCP server and the sync-thread file watcher can both hold open
//! connections concurrently without lock contention.

use rusqlite::Connection;

pub fn open(db_path: &str) -> rusqlite::Result<Connection> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA busy_timeout = 5000;
         PRAGMA foreign_keys = ON;",
    )?;
    init_schema(&conn)?;
    Ok(conn)
}

pub fn open_in_memory() -> rusqlite::Result<Connection> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    init_schema(&conn)?;
    Ok(conn)
}

pub fn init_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(SCHEMA_SQL)
}

pub const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS task (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    status TEXT DEFAULT 'todo',
    provider TEXT DEFAULT 'manual',
    source_id TEXT,
    due_date DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    is_deleted INTEGER DEFAULT 0
);
CREATE UNIQUE INDEX IF NOT EXISTS idx_task_source_id ON task(source_id);
CREATE INDEX IF NOT EXISTS idx_task_status ON task(status);
CREATE INDEX IF NOT EXISTS idx_task_due_date ON task(due_date);

CREATE TABLE IF NOT EXISTS time_block (
    id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL,
    start_time DATETIME NOT NULL,
    end_time DATETIME NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    is_deleted INTEGER DEFAULT 0,
    FOREIGN KEY (task_id) REFERENCES task (id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_time_block_start ON time_block(start_time);

CREATE TABLE IF NOT EXISTS calendar_account (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    display_name TEXT NOT NULL,
    color TEXT,
    auth_data TEXT,
    sync_cursor TEXT,
    refresh_interval_secs INTEGER DEFAULT 900,
    last_sync_at DATETIME
);

CREATE TABLE IF NOT EXISTS calendar_event (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL REFERENCES calendar_account(id) ON DELETE CASCADE,
    remote_id TEXT NOT NULL,
    title TEXT NOT NULL,
    start_time DATETIME NOT NULL,
    end_time DATETIME,
    is_all_day INTEGER DEFAULT 0,
    location TEXT,
    notes TEXT,
    updated_at DATETIME,
    is_deleted INTEGER DEFAULT 0,
    UNIQUE(account_id, remote_id)
);
CREATE INDEX IF NOT EXISTS idx_calendar_event_start ON calendar_event(start_time);

CREATE TABLE IF NOT EXISTS watchlist_item (
    id TEXT PRIMARY KEY,
    simkl_id TEXT NOT NULL,
    media_type TEXT NOT NULL,
    title TEXT NOT NULL,
    release_date DATETIME,
    episode_info TEXT,
    watched INTEGER DEFAULT 0,
    UNIQUE(simkl_id, media_type, episode_info)
);

CREATE TABLE IF NOT EXISTS followed_artist (
    id TEXT PRIMARY KEY,
    mbid TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS release_cache (
    id TEXT PRIMARY KEY,
    artist_mbid TEXT NOT NULL REFERENCES followed_artist(mbid) ON DELETE CASCADE,
    title TEXT NOT NULL,
    release_type TEXT,
    release_date DATE,
    UNIQUE(artist_mbid, title, release_date)
);

CREATE TABLE IF NOT EXISTS integration_metadata (
    provider TEXT PRIMARY KEY,
    sync_cursor TEXT,
    config_data TEXT,
    last_sync_at DATETIME
);

CREATE TABLE IF NOT EXISTS sync_log (
    id TEXT PRIMARY KEY,
    item_id TEXT NOT NULL,
    field_changed TEXT NOT NULL,
    old_value TEXT,
    new_value TEXT,
    source TEXT NOT NULL,
    timestamp DATETIME DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX IF NOT EXISTS idx_sync_log_item ON sync_log(item_id);
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_applies_cleanly_and_is_idempotent() {
        let conn = open_in_memory().expect("open in-memory db");
        // Calling init_schema again must not error (all statements use IF NOT EXISTS).
        init_schema(&conn).expect("re-applying schema should be a no-op");

        let table_count: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(table_count >= 9, "expected all 9 core tables to exist");
    }
}
