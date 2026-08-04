//! Phase 0 vertical slice: `task` + `time_block` CRUD. This is the part of
//! the plan that should be solid and fully tested *before* Obsidian sync or
//! the MCP server get layered on top (DESIGN AND IMPLEMENTATION PLAN.md §12,
//! Phase 0). Nothing in here talks to the filesystem or the network.

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use ulid::Ulid;

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    pub provider: String,
    pub source_id: Option<String>,
    pub due_date: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
    pub is_deleted: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TaskFilter {
    pub status: Option<String>,
    pub provider: Option<String>,
    pub due_before: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default)]
pub struct TaskPatch {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub due_date: Option<Option<DateTime<Utc>>>,
}

fn row_to_task(row: &rusqlite::Row) -> rusqlite::Result<Task> {
    Ok(Task {
        id: row.get("id")?,
        title: row.get("title")?,
        description: row.get("description")?,
        status: row.get("status")?,
        provider: row.get("provider")?,
        source_id: row.get("source_id")?,
        due_date: row.get("due_date")?,
        updated_at: row.get("updated_at")?,
        is_deleted: row.get::<_, i64>("is_deleted")? != 0,
    })
}

pub fn create_task(
    conn: &Connection,
    title: &str,
    description: Option<&str>,
    provider: &str,
    source_id: Option<&str>,
    due_date: Option<DateTime<Utc>>,
) -> rusqlite::Result<Task> {
    let title = title.trim();
    assert!(!title.is_empty(), "title must not be empty");

    let id = Ulid::new().to_string();
    let now = Utc::now();

    conn.execute(
        "INSERT INTO task (id, title, description, provider, source_id, due_date, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
        params![id, title, description, provider, source_id, due_date, now],
    )?;

    get_task(conn, &id)?.ok_or_else(|| {
        rusqlite::Error::QueryReturnedNoRows
    })
}

pub fn get_task(conn: &Connection, id: &str) -> rusqlite::Result<Option<Task>> {
    conn.query_row(
        "SELECT id, title, description, status, provider, source_id, due_date, updated_at, is_deleted
         FROM task WHERE id = ?1",
        params![id],
        row_to_task,
    )
    .optional()
}

/// Upsert by `source_id` -- the entry point external providers (Obsidian,
/// Notion) use so identity stays stable across re-syncs. `ON CONFLICT` only
/// fires when `source_id` is non-null and already present, matching the
/// unique index on `task.source_id`.
pub fn upsert_task_by_source_id(
    conn: &Connection,
    title: &str,
    status: &str,
    provider: &str,
    source_id: &str,
    due_date: Option<DateTime<Utc>>,
) -> rusqlite::Result<Task> {
    let now = Utc::now();
    let new_id = Ulid::new().to_string();

    conn.execute(
        "INSERT INTO task (id, title, status, provider, source_id, due_date, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)
         ON CONFLICT(source_id) DO UPDATE SET
            title = excluded.title,
            status = excluded.status,
            due_date = excluded.due_date,
            updated_at = excluded.updated_at,
            is_deleted = 0",
        params![new_id, title.trim(), status, provider, source_id, due_date, now],
    )?;

    conn.query_row(
        "SELECT id, title, description, status, provider, source_id, due_date, updated_at, is_deleted
         FROM task WHERE source_id = ?1",
        params![source_id],
        row_to_task,
    )
}

pub fn update_task(conn: &Connection, id: &str, patch: TaskPatch) -> rusqlite::Result<Option<Task>> {
    if get_task(conn, id)?.is_none() {
        return Ok(None);
    }
    let now = Utc::now();

    if let Some(title) = &patch.title {
        conn.execute("UPDATE task SET title = ?1, updated_at = ?2 WHERE id = ?3", params![title, now, id])?;
    }
    if let Some(description) = &patch.description {
        conn.execute("UPDATE task SET description = ?1, updated_at = ?2 WHERE id = ?3", params![description, now, id])?;
    }
    if let Some(status) = &patch.status {
        conn.execute("UPDATE task SET status = ?1, updated_at = ?2 WHERE id = ?3", params![status, now, id])?;
    }
    if let Some(due_date) = patch.due_date {
        conn.execute("UPDATE task SET due_date = ?1, updated_at = ?2 WHERE id = ?3", params![due_date, now, id])?;
    }

    get_task(conn, id)
}

/// Soft delete only -- `is_deleted = 1`, never a real `DELETE FROM`, so the
/// row survives for the (future) archive/recovery view mentioned in the
/// design doc's conflict table. Cascades to `time_block` via its own
/// `is_deleted` flag being checked at query time, not via `ON DELETE CASCADE`
/// (that FK cascade only fires on a hard delete, which we deliberately never do).
pub fn delete_task(conn: &Connection, id: &str) -> rusqlite::Result<bool> {
    let now = Utc::now();
    let affected = conn.execute(
        "UPDATE task SET is_deleted = 1, updated_at = ?1 WHERE id = ?2 AND is_deleted = 0",
        params![now, id],
    )?;
    conn.execute(
        "UPDATE time_block SET is_deleted = 1, updated_at = ?1 WHERE task_id = ?2",
        params![now, id],
    )?;
    Ok(affected > 0)
}

pub fn list_tasks(conn: &Connection, filter: &TaskFilter) -> rusqlite::Result<Vec<Task>> {
    let mut sql = String::from(
        "SELECT id, title, description, status, provider, source_id, due_date, updated_at, is_deleted
         FROM task WHERE is_deleted = 0",
    );
    let mut args: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(status) = &filter.status {
        sql.push_str(" AND status = ?");
        args.push(Box::new(status.clone()));
    }
    if let Some(provider) = &filter.provider {
        sql.push_str(" AND provider = ?");
        args.push(Box::new(provider.clone()));
    }
    if let Some(due_before) = filter.due_before {
        sql.push_str(" AND due_date IS NOT NULL AND due_date < ?");
        args.push(Box::new(due_before));
    }
    sql.push_str(" ORDER BY due_date IS NULL, due_date ASC");

    let mut stmt = conn.prepare(&sql)?;
    let refs: Vec<&dyn rusqlite::types::ToSql> = args.iter().map(|b| b.as_ref()).collect();
    let rows = stmt.query_map(refs.as_slice(), row_to_task)?;
    rows.collect()
}

pub fn create_time_block(
    conn: &Connection,
    task_id: &str,
    start_time: DateTime<Utc>,
    end_time: DateTime<Utc>,
) -> Result<String, TimeBlockError> {
    if end_time <= start_time {
        return Err(TimeBlockError::InvalidRange);
    }
    if get_task(conn, task_id)?.is_none() {
        return Err(TimeBlockError::TaskNotFound);
    }

    let id = Ulid::new().to_string();
    let now = Utc::now();
    conn.execute(
        "INSERT INTO time_block (id, task_id, start_time, end_time, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![id, task_id, start_time, end_time, now],
    )?;
    Ok(id)
}

#[derive(Debug, thiserror::Error)]
pub enum TimeBlockError {
    #[error("end_time must be after start_time")]
    InvalidRange,
    #[error("task does not exist")]
    TaskNotFound,
    #[error(transparent)]
    Db(#[from] rusqlite::Error),
}

/// One row of a merged day view: a scheduled task-block, standing in for the
/// union query `get_daily_schedule` (§5) performs before the MCP tool formats
/// it as text. `calendar_event` and release-marker rows are intentionally
/// out of scope here -- see the TODO on `get_daily_schedule` below.
#[derive(Debug, Clone)]
pub struct ScheduledBlock {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub title: String,
    pub status: String,
}

pub fn get_daily_schedule(conn: &Connection, date: chrono::NaiveDate) -> rusqlite::Result<Vec<ScheduledBlock>> {
    // TODO(Phase 3+): union in `calendar_event` (once accounts exist) and
    // same-day `watchlist_item` / `release_cache` rows, per DESIGN AND
    // IMPLEMENTATION PLAN.md §5. Phase 0 only has tasks/time_blocks to show.
    let date_str = date.format("%Y-%m-%d").to_string();
    let mut stmt = conn.prepare(
        "SELECT tb.start_time, tb.end_time, t.title, t.status
         FROM time_block tb
         JOIN task t ON tb.task_id = t.id
         WHERE date(tb.start_time) = ?1 AND tb.is_deleted = 0 AND t.is_deleted = 0
         ORDER BY tb.start_time ASC",
    )?;
    let rows = stmt.query_map(params![date_str], |row| {
        Ok(ScheduledBlock {
            start_time: row.get(0)?,
            end_time: row.get(1)?,
            title: row.get(2)?,
            status: row.get(3)?,
        })
    })?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use chrono::Duration;

    #[test]
    fn create_and_fetch_roundtrip() {
        let conn = open_in_memory().unwrap();
        let task = create_task(&conn, "Write tests", None, "manual", None, None).unwrap();
        let fetched = get_task(&conn, &task.id).unwrap().unwrap();
        assert_eq!(fetched.title, "Write tests");
        assert_eq!(fetched.status, "todo");
        assert!(!fetched.is_deleted);
    }

    #[test]
    fn upsert_by_source_id_updates_not_duplicates() {
        let conn = open_in_memory().unwrap();
        let first = upsert_task_by_source_id(&conn, "Buy milk", "todo", "obsidian", "obsidian_abc123", None).unwrap();
        let second = upsert_task_by_source_id(&conn, "Buy milk and eggs", "done", "obsidian", "obsidian_abc123", None).unwrap();

        assert_eq!(first.id, second.id, "same source_id must map to the same row");
        assert_eq!(second.title, "Buy milk and eggs");
        assert_eq!(second.status, "done");

        let all = list_tasks(&conn, &TaskFilter::default()).unwrap();
        assert_eq!(all.len(), 1, "must not have created a duplicate row");
    }

    #[test]
    fn soft_delete_cascades_to_time_blocks_and_is_filtered() {
        let conn = open_in_memory().unwrap();
        let task = create_task(&conn, "Deep work", None, "manual", None, None).unwrap();
        let now = Utc::now();
        create_time_block(&conn, &task.id, now, now + Duration::hours(1)).unwrap();

        assert!(delete_task(&conn, &task.id).unwrap());
        assert!(list_tasks(&conn, &TaskFilter::default()).unwrap().is_empty());

        let today = now.date_naive();
        assert!(get_daily_schedule(&conn, today).unwrap().is_empty(), "deleted task's block must not show up");
    }

    #[test]
    fn time_block_rejects_inverted_range() {
        let conn = open_in_memory().unwrap();
        let task = create_task(&conn, "Task", None, "manual", None, None).unwrap();
        let now = Utc::now();
        let err = create_time_block(&conn, &task.id, now, now - Duration::minutes(1)).unwrap_err();
        assert!(matches!(err, TimeBlockError::InvalidRange));
    }
}
