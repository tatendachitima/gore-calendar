//! Shared data model. See DESIGN AND IMPLEMENTATION PLAN.md §3.
//!
//! `ScheduleItem` is the unifying shape every provider returns from `sync()`.
//! It deliberately covers four different real-world things (Task / Event /
//! Release / Episode) with one struct so the aggregator and MCP server don't
//! need per-kind branching -- but callers should still respect `kind` before
//! e.g. offering to drag something onto a time block (Events and Releases
//! from most providers are read-only; check `ProviderCapabilities`).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScheduleItemKind {
    Task,
    Event,
    Release,
    Episode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleItem {
    /// Globally unique: "{provider_id}:{remote_id}".
    pub id: String,
    pub provider_id: String,
    pub kind: ScheduleItemKind,
    pub title: String,
    pub start: DateTime<Utc>,
    /// `None` for all-day items and for undated tasks.
    pub end: Option<DateTime<Utc>>,
    pub is_all_day: bool,
    /// Only meaningful for `ScheduleItemKind::Task`: "todo" | "in_progress" | "done".
    pub status: Option<String>,
    /// Deep link back to the source (Notion page, .md file, Simkl page, etc.).
    pub url: Option<String>,
    /// Provider-specific extra fields that don't fit the common shape.
    pub metadata: Value,
    /// Used for last-write-wins conflict resolution against the provider's
    /// own "last modified" field. See DESIGN AND IMPLEMENTATION PLAN.md §11.
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewScheduleItem {
    pub title: String,
    pub start: DateTime<Utc>,
    pub end: Option<DateTime<Utc>>,
    pub is_all_day: bool,
    pub metadata: Value,
}

/// A partial update. `end: Some(None)` means "clear the end time"; `end: None`
/// means "don't touch the end time" -- the double-Option is intentional.
#[derive(Debug, Clone, Default)]
pub struct ScheduleItemPatch {
    pub title: Option<String>,
    pub start: Option<DateTime<Utc>>,
    pub end: Option<Option<DateTime<Utc>>>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct ProviderCapabilities {
    pub can_write: bool,
    pub two_way_sync: bool,
}

impl ProviderCapabilities {
    pub const READ_ONLY: Self = Self { can_write: false, two_way_sync: false };
    pub const TWO_WAY: Self = Self { can_write: true, two_way_sync: true };
}

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("network error: {0}")]
    Network(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("not supported by this provider")]
    Unsupported,
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
}
