//! Solstice core: the single implementation of schema, CRUD, provider
//! aggregation, Obsidian sync, and the MCP server, shared by every client
//! (Tauri desktop, Kotlin/uniffi-rs Android, and the MCP stdio server itself).
//!
//! See "DESIGN AND IMPLEMENTATION PLAN.md" in the project root for the full
//! design rationale. This crate implements the Phase 0-2 vertical slice from
//! that document's roadmap (§12): schema + CRUD, Obsidian sync with the fixed
//! comment-embedded ID scheme (§6), and the MCP server (§5). Providers for
//! Notion / CalDAV / Google / Outlook / Simkl / MusicBrainz (§7-10) are left
//! as stubs in `provider.rs` marking the extension points for Phases 3-6.

pub mod models;
pub mod db;
pub mod tasks;
pub mod obsidian;
pub mod provider;
pub mod mcp;

pub use models::{
    NewScheduleItem, ProviderCapabilities, ProviderError, ScheduleItem, ScheduleItemKind,
    ScheduleItemPatch,
};
