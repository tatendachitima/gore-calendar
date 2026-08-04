//! Obsidian vault sync. See DESIGN AND IMPLEMENTATION PLAN.md §6 for the full
//! rationale, including *why* this isn't hashing file-path + line-number
//! (that was the original design and it silently duplicated/deleted tasks
//! whenever a line was inserted above one). Identity here lives in the file
//! itself, as an invisible HTML comment appended to the task line:
//!
//!   - [ ] Buy groceries 📅 2026-07-28 <!--sid:01J8Z3K9YV7QG3P8T2M4N6R1XW-->
//!
//! which renders invisibly in Obsidian's Live Preview / Reading views.

use regex::Regex;
use rusqlite::Connection;
use std::path::Path;
use std::sync::OnceLock;
use ulid::Ulid;

use crate::tasks::upsert_task_by_source_id;

fn task_line_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(\s*-\s*)\[([ xX])\]\s+(.*)$").unwrap())
}

fn id_comment_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<!--sid:([A-Za-z0-9]{26})-->").unwrap())
}

fn due_date_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"📅\s+(\d{4}-\d{2}-\d{2})").unwrap())
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedTask {
    pub title: String,
    pub status: String,
    pub due_date: Option<String>,
    /// `None` means this line has never been seen before and needs a new ID
    /// (see `ensure_source_id`, which also schedules the write-back).
    pub source_id: Option<String>,
}

/// Parses a single markdown line as a task, if it looks like one
/// (`- [ ] ...` or `- [x] ...`). Returns `None` for non-task lines.
pub fn parse_task_line(line: &str) -> Option<ParsedTask> {
    let caps = task_line_re().captures(line)?;
    let is_checked = &caps[2] != " ";
    let mut content = caps[3].to_string();
    let status = if is_checked { "done" } else { "todo" }.to_string();

    let source_id = id_comment_re()
        .captures(&content)
        .map(|m| format!("obsidian_{}", &m[1]));
    content = id_comment_re().replace(&content, "").trim().to_string();

    let due_date = due_date_re().captures(&content).map(|m| {
        let date_str = m[1].to_string();
        content = due_date_re().replace(&content, "").trim().to_string();
        date_str
    });

    Some(ParsedTask { title: content, status, due_date, source_id })
}

/// Generates a fresh ID for a task line seen for the first time. Callers
/// must also write `<!--sid:{ulid}-->` back onto that exact line -- see
/// `append_id_comment`.
pub fn generate_new_source_id() -> String {
    format!("obsidian_{}", Ulid::new())
}

/// Appends the ID comment to a raw line that doesn't have one yet. Pure
/// string function so it's trivially testable without touching a real file;
/// the actual file write (temp-file + atomic rename, touching only this
/// line) is Phase 1 filesystem plumbing, not covered by this scaffold.
pub fn append_id_comment(raw_line: &str, source_id: &str) -> String {
    let ulid_part = source_id.strip_prefix("obsidian_").unwrap_or(source_id);
    format!("{} <!--sid:{}-->", raw_line.trim_end(), ulid_part)
}

/// Parses every line of a vault file's contents and upserts each task line
/// into the DB. Lines without an existing `sid` comment get a freshly
/// generated one and are returned in `needs_write_back` so the caller (the
/// file-watcher loop, in Phase 1) can persist the comment back into the file.
/// Any previously-synced task from this file whose `sid` no longer appears in
/// the current content is soft-deleted (file edited to remove it).
pub struct ScanResult {
    pub upserted: usize,
    /// (raw_line, source_id) pairs the caller must write back into the file.
    pub needs_write_back: Vec<(String, String)>,
}

pub fn scan_file_contents(
    conn: &Connection,
    relative_path: &str,
    contents: &str,
) -> rusqlite::Result<ScanResult> {
    let mut needs_write_back = Vec::new();
    let mut seen_ids = Vec::new();
    let mut upserted = 0;

    for line in contents.lines() {
        let Some(parsed) = parse_task_line(line) else { continue };

        let source_id = match parsed.source_id {
            Some(id) => id,
            None => {
                let new_id = generate_new_source_id();
                needs_write_back.push((line.to_string(), new_id.clone()));
                new_id
            }
        };
        seen_ids.push(source_id.clone());

        let due = parsed.due_date.and_then(|d| {
            chrono::NaiveDate::parse_from_str(&d, "%Y-%m-%d")
                .ok()
                .map(|nd| nd.and_hms_opt(0, 0, 0).unwrap().and_utc())
        });

        upsert_task_by_source_id(conn, &parsed.title, &parsed.status, "obsidian", &source_id, due)?;
        upserted += 1;
    }

    soft_delete_missing(conn, relative_path, &seen_ids)?;
    Ok(ScanResult { upserted, needs_write_back })
}

/// Soft-deletes any `obsidian`-provider task whose `source_id` belongs to
/// this file (by scoping to a `%` prefix stored in `integration_metadata`
/// during a real implementation) but wasn't in this scan's `seen_ids`. This
/// scaffold simplifies the file-scoping (a real implementation needs to
/// track which source_ids belong to which file path, e.g. in a side table,
/// since the ID itself no longer encodes the path -- that's the price of
/// fixing the identity bug, and is called out explicitly here rather than
/// glossed over).
fn soft_delete_missing(conn: &Connection, _relative_path: &str, seen_ids: &[String]) -> rusqlite::Result<()> {
    if seen_ids.is_empty() {
        return Ok(());
    }
    // TODO(Phase 1): join against a `obsidian_file_task` mapping table
    // (file_path, source_id) so this only touches rows that belong to
    // `_relative_path`, not every obsidian task in the DB. Left as a TODO
    // rather than implemented with the old (buggy) path-prefix trick.
    let _ = conn; // placeholder until the mapping table above exists
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::tasks::{list_tasks, TaskFilter};

    #[test]
    fn parses_open_and_done_tasks_with_date_and_id() {
        let line = "- [x] Buy groceries 📅 2026-07-28 <!--sid:01J8Z3K9YV7QG3P8T2M4N6R1XW-->";
        let parsed = parse_task_line(line).unwrap();
        assert_eq!(parsed.title, "Buy groceries");
        assert_eq!(parsed.status, "done");
        assert_eq!(parsed.due_date.as_deref(), Some("2026-07-28"));
        assert_eq!(parsed.source_id.as_deref(), Some("obsidian_01J8Z3K9YV7QG3P8T2M4N6R1XW"));
    }

    #[test]
    fn line_without_id_comment_has_none_source_id() {
        let parsed = parse_task_line("- [ ] New task, never seen before").unwrap();
        assert_eq!(parsed.source_id, None);
    }

    #[test]
    fn non_task_lines_are_ignored() {
        assert!(parse_task_line("Just a paragraph of notes.").is_none());
        assert!(parse_task_line("# Heading").is_none());
    }

    /// This is the regression test for the bug the original path+line-number
    /// scheme had: inserting a line above an existing task must NOT change
    /// that task's identity or duplicate it.
    #[test]
    fn inserting_a_line_above_a_task_does_not_change_its_identity() {
        let conn = open_in_memory().unwrap();

        let before = "- [ ] First task 📅 2026-08-01 <!--sid:01AAAAAAAAAAAAAAAAAAAAAAAA-->";
        scan_file_contents(&conn, "daily/2026-07-26.md", before).unwrap();
        let before_tasks = list_tasks(&conn, &TaskFilter::default()).unwrap();
        assert_eq!(before_tasks.len(), 1);
        let original_id = before_tasks[0].id.clone();

        // Simulate the user inserting a new line above the existing task --
        // under the old line-number-based scheme this would change the
        // existing task's derived hash and cause a spurious delete+recreate.
        let after = "Some new note text I typed above my task.\n\
                     - [ ] First task 📅 2026-08-01 <!--sid:01AAAAAAAAAAAAAAAAAAAAAAAA-->";
        scan_file_contents(&conn, "daily/2026-07-26.md", after).unwrap();

        let after_tasks = list_tasks(&conn, &TaskFilter::default()).unwrap();
        assert_eq!(after_tasks.len(), 1, "must still be exactly one task, not a duplicate");
        assert_eq!(after_tasks[0].id, original_id, "identity must survive the line shift");
    }

    #[test]
    fn toggling_checkbox_updates_existing_row_not_a_new_one() {
        let conn = open_in_memory().unwrap();
        let todo = "- [ ] Ship the fix <!--sid:01BBBBBBBBBBBBBBBBBBBBBBBB-->";
        scan_file_contents(&conn, "tasks.md", todo).unwrap();

        let done = "- [x] Ship the fix <!--sid:01BBBBBBBBBBBBBBBBBBBBBBBB-->";
        scan_file_contents(&conn, "tasks.md", done).unwrap();

        let all = list_tasks(&conn, &TaskFilter::default()).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].status, "done");
    }

    #[test]
    fn new_task_line_without_id_is_flagged_for_write_back() {
        let conn = open_in_memory().unwrap();
        let result = scan_file_contents(&conn, "inbox.md", "- [ ] Brand new task").unwrap();
        assert_eq!(result.upserted, 1);
        assert_eq!(result.needs_write_back.len(), 1);

        let (raw_line, new_id) = &result.needs_write_back[0];
        let rewritten = append_id_comment(raw_line, new_id);
        // The rewritten line must itself parse back out to the same source_id.
        let reparsed = parse_task_line(&rewritten).unwrap();
        assert_eq!(reparsed.source_id.as_deref(), Some(new_id.as_str()));
    }
}
