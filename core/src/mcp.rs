//! MCP server: exposes the planner over `stdio` for AI agents (Claude Code,
//! OpenCode). See DESIGN AND IMPLEMENTATION PLAN.md §5.
//!
//! Seven tools, not the original three -- the original draft could create
//! tasks and read one day's schedule but couldn't edit, delete, list, or
//! trigger a sync, which isn't enough for an agent to actually manage a
//! schedule rather than just append to it blindly.
//!
//! NOTE: written against the `rmcp` crate's macro-based API shape from the
//! original design sketch (`#[tool_router]` / `#[tool]` / `CallToolResult`).
//! `rmcp` is a young, fast-moving crate -- treat the exact macro syntax here
//! as "this is the intended shape," and adjust to whatever the installed
//! `rmcp` version actually expects. This module has not been compiled.

use chrono::{DateTime, NaiveDate, Utc};
use rmcp::{model::*, tool, tool_router, ErrorData as McpError};
use rusqlite::Connection;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::tasks::{self, TaskFilter, TaskPatch};
// NOTE: intentionally calling everything as `tasks::foo(...)` below rather
// than importing `foo` unqualified. The MCP tool methods on this struct are
// named to match the tool list in DESIGN AND IMPLEMENTATION PLAN.md §5
// exactly (`update_task`, `delete_task`, `list_tasks`, `get_daily_schedule`),
// which would collide with unqualified imports of the same-named functions
// from `crate::tasks`.

pub struct PlannerMcpServer {
    db: Arc<Mutex<Connection>>,
}

impl PlannerMcpServer {
    pub fn new(db_path: &str) -> rusqlite::Result<Self> {
        let conn = crate::db::open(db_path)?;
        Ok(Self { db: Arc::new(Mutex::new(conn)) })
    }

    async fn with_db<F, R>(&self, f: F) -> Result<R, McpError>
    where
        F: FnOnce(&Connection) -> Result<R, McpError> + Send + 'static,
        R: Send + 'static,
    {
        let db = self.db.clone();
        tokio::task::spawn_blocking(move || {
            let conn = db.blocking_lock();
            f(&conn)
        })
        .await
        .map_err(|e| McpError::internal_error(format!("task join failed: {e}")))?
    }
}

fn parse_date(date: &str) -> Result<NaiveDate, McpError> {
    NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d")
        .map_err(|_| McpError::invalid_params("date must be in YYYY-MM-DD format (e.g. 2026-07-28)"))
}

fn parse_datetime(value: &str, field: &str) -> Result<DateTime<Utc>, McpError> {
    DateTime::parse_from_rfc3339(value.trim())
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|_| McpError::invalid_params(format!("{field} must be RFC 3339, e.g. 2026-07-28T09:00:00Z")))
}

#[tool_router]
impl PlannerMcpServer {
    #[tool(description = "Add a new task to the planner inbox")]
    async fn add_inbox_task(&self, title: String, description: Option<String>) -> Result<CallToolResult, McpError> {
        let title = title.trim().to_string();
        if title.is_empty() {
            return Err(McpError::invalid_params("title must not be empty"));
        }
        self.with_db(move |db| {
            let task = tasks::create_task(db, &title, description.as_deref(), "manual", None, None)
                .map_err(|e| McpError::internal_error(e.to_string()))?;
            Ok(CallToolResult::success(vec![Content::text(format!(
                "Added task '{}' with ID: {}",
                task.title, task.id
            ))]))
        })
        .await
    }

    #[tool(description = "Update an existing task's title, description, status, or due date")]
    async fn update_task(
        &self,
        task_id: String,
        title: Option<String>,
        description: Option<String>,
        status: Option<String>,
        due_date: Option<String>,
    ) -> Result<CallToolResult, McpError> {
        if let Some(s) = &status {
            if !["todo", "in_progress", "done"].contains(&s.as_str()) {
                return Err(McpError::invalid_params("status must be one of: todo, in_progress, done"));
            }
        }
        let due_date = due_date
            .map(|d| parse_date(&d).map(|nd| nd.and_hms_opt(0, 0, 0).unwrap().and_utc()))
            .transpose()?;

        self.with_db(move |db| {
            let patch = TaskPatch { title, description, status, due_date: due_date.map(Some) };
            let updated = tasks::update_task(db, &task_id, patch).map_err(|e| McpError::internal_error(e.to_string()))?;
            match updated {
                Some(t) => Ok(CallToolResult::success(vec![Content::text(format!("Updated task '{}'", t.title))])),
                None => Err(McpError::invalid_params(format!("no task with id '{task_id}'"))),
            }
        })
        .await
    }

    #[tool(description = "Delete (soft-delete) a task and its scheduled time block, if any")]
    async fn delete_task(&self, task_id: String) -> Result<CallToolResult, McpError> {
        self.with_db(move |db| {
            let deleted = tasks::delete_task(db, &task_id).map_err(|e| McpError::internal_error(e.to_string()))?;
            if deleted {
                Ok(CallToolResult::success(vec![Content::text(format!("Deleted task {task_id}"))]))
            } else {
                Err(McpError::invalid_params(format!("no task with id '{task_id}'")))
            }
        })
        .await
    }

    #[tool(description = "List tasks in the inbox, optionally filtered by status or provider")]
    async fn list_tasks(&self, status: Option<String>, provider: Option<String>) -> Result<CallToolResult, McpError> {
        self.with_db(move |db| {
            let filter = TaskFilter { status, provider, due_before: None };
            let all = tasks::list_tasks(db, &filter).map_err(|e| McpError::internal_error(e.to_string()))?;
            if all.is_empty() {
                return Ok(CallToolResult::success(vec![Content::text("No matching tasks.".to_string())]));
            }
            let lines: Vec<String> = all
                .iter()
                .map(|t| format!("[{}] {} (status: {}, provider: {})", t.id, t.title, t.status, t.provider))
                .collect();
            Ok(CallToolResult::success(vec![Content::text(lines.join("\n"))]))
        })
        .await
    }

    #[tool(description = "Get everything scheduled for a given date (YYYY-MM-DD): time-blocked tasks today. \
                           (Calendar-account events and release markers join this query starting Phase 3+.)")]
    async fn get_daily_schedule(&self, date: String) -> Result<CallToolResult, McpError> {
        let parsed_date = parse_date(&date)?;
        self.with_db(move |db| {
            let blocks = tasks::get_daily_schedule(db, parsed_date).map_err(|e| McpError::internal_error(e.to_string()))?;
            let output = if blocks.is_empty() {
                format!("No tasks scheduled for {}.", parsed_date.format("%Y-%m-%d"))
            } else {
                blocks
                    .iter()
                    .map(|b| {
                        format!(
                            "[{} - {}] {} (status: {})",
                            b.start_time.format("%H:%M"),
                            b.end_time.format("%H:%M"),
                            b.title,
                            b.status
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            Ok(CallToolResult::success(vec![Content::text(output)]))
        })
        .await
    }

    #[tool(description = "Schedule an existing task onto the calendar for a specific time window (RFC 3339 timestamps)")]
    async fn create_time_block(&self, task_id: String, start_time: String, end_time: String) -> Result<CallToolResult, McpError> {
        let start = parse_datetime(&start_time, "start_time")?;
        let end = parse_datetime(&end_time, "end_time")?;

        self.with_db(move |db| {
            tasks::create_time_block(db, &task_id, start, end).map_err(|e| match e {
                tasks::TimeBlockError::InvalidRange => McpError::invalid_params("end_time must be after start_time"),
                tasks::TimeBlockError::TaskNotFound => McpError::invalid_params(format!("task '{task_id}' does not exist")),
                tasks::TimeBlockError::Db(err) => McpError::internal_error(err.to_string()),
            })?;
            Ok(CallToolResult::success(vec![Content::text(format!(
                "Scheduled from {start} to {end}."
            ))]))
        })
        .await
    }

    #[tool(description = "Trigger an on-demand sync for one provider (e.g. after writing a task into Obsidian directly)")]
    async fn sync_provider(&self, provider_id: String) -> Result<CallToolResult, McpError> {
        // TODO(Phase 3+): look the provider up in a live ProviderRegistry and
        // call `.sync()`. Not wired yet because no provider besides Obsidian
        // (Phase 1, filesystem-triggered, not MCP-triggered) exists as a
        // running instance at the point this scaffold was written.
        Err(McpError::internal_error(format!(
            "sync_provider('{provider_id}') not wired yet -- needs a live ProviderRegistry (Phase 3+)"
        )))
    }
}
