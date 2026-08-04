---
dv_async_trait:
  - async_trait
  - async_trait
dv_use regex: Regex;
dv_use sha2: "{Sha256, Digest};"
dv_"obsidian_{}", ulid: Ulid::new().to_string()
dv_obsidian_-ulid: Ulid::new().to_string()
---
# System Architecture, Design, and Implementation Plan: Solstice (Local-First Planner & Calendar)

> **Revision note (2026-07-26):** This document is the single source of truth for the project.
> A previous version of this plan (Rust/Tauri/Kotlin, Obsidian-only) and a separate "solstice-calendar"
> project skill (Flutter/Riverpod/Drift, Obsidian+Notion+Simkl+MusicBrainz) had drifted apart and
> described two different, incompatible apps. This revision resolves that: **the stack is Rust +
> Tauri + Kotlin/uniffi-rs** (as originally planned), and **the integration scope is the full set**
> (Obsidian, Notion, Simkl, MusicBrainz) **plus real calendar-account sync** (Google Calendar, Outlook,
> generic CalDAV/ICS) so the app actually unifies calendar accounts the way Morgen.so does, not just
> task sources. The old Flutter skill has been rewritten to match this document — there is now one plan.

## 1. Executive Summary & Vision

Solstice is a cross-platform (Windows, Linux, Android), offline-first calendar and task planner with
a minimalist, typography-driven Notion-style UI. It has two jobs that most competitors split across
separate apps:

1. **Unify calendar accounts**, like Morgen.so — Google Calendar, Outlook/Microsoft 365, and any
   CalDAV or ICS-subscribable calendar all merge into one timeline, read (and where the protocol
   allows, write) through a single interface.
2. **Unify task sources**, like Akiflow — local tasks, Obsidian vault TaskNotes, and Notion database
   rows all land in one inbox that can be dragged onto the timeline as time blocks.

On top of that, it tracks **release dates** (Simkl watchlist episodes/movies, MusicBrainz album/single
releases from followed artists) as lightweight all-day markers, and exposes a native **Model Context
Protocol (MCP) server** so AI coding assistants (Claude Code, OpenCode) can read the day's schedule and
create/update tasks directly.

---

## 2. Technology Stack & Architecture

| Component | Technology Choice | Rationale |
| :--- | :--- | :--- |
| **Core Engine & Business Logic** | Rust | Compiles natively across all targets; memory-safe; robust async/concurrency for file-watchers, HTTP sync, and the MCP server. One implementation shared by every client. |
| **Local Persistence** | SQLite (via `rusqlite`, WAL mode) | Embedded, fast, supports the relational joins needed to merge tasks/events/releases into one schedule. |
| **Desktop Client (Windows / Linux)** | Tauri + React / TypeScript | Lightweight web-tech UI over a secure Rust backend; the existing `calendar-task-planner.html` prototype is the design/interaction reference to port into React components. |
| **Mobile Client (Android)** | Kotlin + uniffi-rs | UniFFI generates Kotlin bindings from the Rust core automatically, exposing it as a native `.so` via JNI — no logic duplicated on mobile. |
| **AI Integration** | RMCP (Rust Model Context Protocol) | Exposes local calendar/task tools via `stdio` for AI agent interaction. |

**Why not Flutter (rejected alternative):** a Flutter/Riverpod/Drift version of this plan existed
briefly as a separate project skill. It's a reasonable stack on its own, but it would mean rewriting
the Rust core's business logic in Dart with no code sharing with the MCP server, which is a first-class
feature here, not an afterthought. Rust + Tauri + uniffi-rs keeps exactly one implementation of sync,
conflict resolution, and scheduling logic, shared by desktop, mobile, and the MCP server. This decision
is final for v1 — do not reintroduce a Flutter path without updating this doc first.

---

## 3. Data Model

Three different "things" show up on the calendar, and they are **not** the same shape — conflating
them was a design smell in the earlier draft (which only had `task` + `time_block`, no concept of an
externally-owned calendar event). The core model is a unifying `ScheduleItem`:

```rust
pub enum ScheduleItemKind { Task, Event, Release, Episode }

pub struct ScheduleItem {
    pub id: String,                    // "{provider_id}:{remote_id}", globally unique
    pub provider_id: String,           // "manual" | "obsidian" | "notion" | "google" | "outlook" | "caldav:<account>" | "simkl" | "musicbrainz"
    pub kind: ScheduleItemKind,
    pub title: String,
    pub start: DateTime<Utc>,
    pub end: Option<DateTime<Utc>>,    // None for all-day / undated tasks
    pub is_all_day: bool,
    pub status: Option<String>,        // todo | in_progress | done (Task kind only)
    pub url: Option<String>,           // deep link back to source (Notion page, .md file, Simkl page)
    pub metadata: serde_json::Value,   // provider-specific extra fields
    pub updated_at: DateTime<Utc>,     // for last-write-wins conflict resolution
}
```

- **Task** — a to-do item. May or may not have a `time_block`. Sources: manual entry, Obsidian, Notion.
- **Event** — owned by an external calendar account (a meeting someone else can also see). Sources:
  Google Calendar, Outlook, CalDAV, ICS subscription. Read/write depends on what the provider allows.
- **Release / Episode** — read-only all-day marker. Sources: Simkl, MusicBrainz.

### Provider Abstraction

Every integration implements one trait, so the aggregator, conflict resolver, and MCP server never
need to know which provider they're talking to:

```rust
#[async_trait::async_trait]
pub trait CalendarProvider: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn capabilities(&self) -> ProviderCapabilities;   // read_only | write_only | two_way

    async fn sync(&self) -> Result<Vec<ScheduleItem>, ProviderError>;
    async fn create_item(&self, item: NewScheduleItem) -> Result<ScheduleItem, ProviderError>;
    async fn update_item(&self, id: &str, patch: ScheduleItemPatch) -> Result<ScheduleItem, ProviderError>;
    async fn delete_item(&self, id: &str) -> Result<(), ProviderError>;
}

pub struct ProviderCapabilities {
    pub can_write: bool,
    pub two_way_sync: bool,
}
```

A `ProviderRegistry` holds one boxed `dyn CalendarProvider` per active integration; a `ScheduleAggregator`
fans out `sync()` calls and merges the results for a given date range. This is the same pattern the
rejected Flutter draft used (`CalendarProvider` / `ProviderRegistry` / `CalendarAggregator`) — it was a
good idea, it's just implemented in Rust now instead of Dart.

---

## 4. Database Schema

```sql
-- Tasks: user-actionable to-dos, from any task-shaped source
CREATE TABLE task (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    status TEXT DEFAULT 'todo',        -- 'todo', 'in_progress', 'done'
    provider TEXT DEFAULT 'manual',    -- 'manual', 'obsidian', 'notion'
    source_id TEXT,                    -- deterministic external ID, see §6
    due_date DATETIME,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    is_deleted INTEGER DEFAULT 0
);
CREATE UNIQUE INDEX idx_task_source_id ON task(source_id);
CREATE INDEX idx_task_status ON task(status);
CREATE INDEX idx_task_due_date ON task(due_date);

-- Time blocks: where a task sits on the calendar canvas
CREATE TABLE time_block (
    id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL,
    start_time DATETIME NOT NULL,
    end_time DATETIME NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    is_deleted INTEGER DEFAULT 0,
    FOREIGN KEY (task_id) REFERENCES task (id) ON DELETE CASCADE
);
CREATE INDEX idx_time_block_start ON time_block(start_time);

-- Calendar accounts: external calendars the user has connected (Morgen.so-style unification)
CREATE TABLE calendar_account (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,            -- 'google' | 'outlook' | 'caldav' | 'ics_subscription'
    display_name TEXT NOT NULL,
    color TEXT,
    auth_data TEXT,                    -- encrypted OAuth token blob, or CalDAV URL+credentials
    sync_cursor TEXT,
    refresh_interval_secs INTEGER DEFAULT 900,
    last_sync_at DATETIME
);

-- Events pulled FROM a calendar_account (meetings, not tasks)
CREATE TABLE calendar_event (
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
CREATE INDEX idx_calendar_event_start ON calendar_event(start_time);

-- Simkl watchlist (movies / TV / anime release markers)
CREATE TABLE watchlist_item (
    id TEXT PRIMARY KEY,
    simkl_id TEXT NOT NULL,
    media_type TEXT NOT NULL,          -- 'movie' | 'tv' | 'anime'
    title TEXT NOT NULL,
    release_date DATETIME,
    episode_info TEXT,                 -- e.g. "S02E04" for TV/anime
    watched INTEGER DEFAULT 0,
    UNIQUE(simkl_id, media_type, episode_info)
);

-- MusicBrainz followed artists + cached upcoming releases
CREATE TABLE followed_artist (
    id TEXT PRIMARY KEY,
    mbid TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL
);
CREATE TABLE release_cache (
    id TEXT PRIMARY KEY,
    artist_mbid TEXT NOT NULL REFERENCES followed_artist(mbid) ON DELETE CASCADE,
    title TEXT NOT NULL,
    release_type TEXT,                 -- 'album' | 'single' | 'ep'
    release_date DATE,
    UNIQUE(artist_mbid, title, release_date)
);

-- Generic per-provider sync state (works for any provider id above)
CREATE TABLE integration_metadata (
    provider TEXT PRIMARY KEY,
    sync_cursor TEXT,
    config_data TEXT,                  -- JSON blob: vault paths, tracked DB ids, etc.
    last_sync_at DATETIME
);

-- Every mutation, for conflict auditability
CREATE TABLE sync_log (
    id TEXT PRIMARY KEY,
    item_id TEXT NOT NULL,
    field_changed TEXT NOT NULL,
    old_value TEXT,
    new_value TEXT,
    source TEXT NOT NULL,
    timestamp DATETIME DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX idx_sync_log_item ON sync_log(item_id);
```

---

## 5. Model Context Protocol (MCP) Server Design

The MCP server runs inside the Rust core and communicates via `stdio`. The original draft only had 3
tools (create-only, no read-back beyond one day, no edit/delete) — that's not enough for an agent to
actually manage a schedule. Expanded tool set:

1. `add_inbox_task(title, description?)` — insert a new manual task.
2. `update_task(task_id, title?, description?, status?, due_date?)` — patch an existing task.
3. `delete_task(task_id)` — soft-delete a task (and cascades to its time_block via `ON DELETE CASCADE`).
4. `list_tasks(status?, provider?, due_before?)` — query the inbox with optional filters.
5. `get_daily_schedule(date)` — union of `time_block`+`task`, `calendar_event`, and any releases due
   that day, ordered by start time. (The original version only queried `time_block`/`task` — it should
   show the whole unified day, including calendar meetings and release markers, or an agent asking
   "what's on today" gets an incomplete answer.)
6. `create_time_block(task_id, start_time, end_time)` — schedule an existing task.
7. `sync_provider(provider_id)` — trigger an on-demand sync for one provider (useful for an agent that
   just wrote a task into Obsidian and wants it to show up immediately, without waiting for the file
   watcher's debounce window).

Implementation follows the same pattern as the original draft (`rmcp` + `tool_router` macros, a
`with_db` helper that hands a blocking SQLite connection to `spawn_blocking`) — only the tool surface
changes. See `core/src/mcp.rs` in the scaffolded crate for the actual implementation.

---

## 6. Obsidian Vault Integration & File Watcher

**This section fixes a real bug in the original draft.** The old scheme derived a task's `source_id`
from `sha256(file_path + line_number)`. That breaks the moment a user edits *any* line above an
existing task — every task below it shifts down one line number, so its hash changes, so the sync
engine treats it as a brand-new task and soft-deletes the "old" one. In a normal Obsidian daily-notes
workflow (where people constantly insert lines above existing tasks) this would misfire on nearly
every edit.

### Fix: identity lives in the file, not in position

Instead of hashing position, each task line gets a stable ID embedded directly in the markdown as an
invisible HTML comment the first time it's seen:

```
- [ ] Buy groceries 📅 2026-07-28 <!--sid:01J8Z3K9YV7QG3P8T2M4N6R1XW-->
```

HTML comments render invisibly in Obsidian's Live Preview and Reading views, so nothing changes
visually for the user. Consequences of this design:

- **Reordering tasks within a file:** no-op — the ID travels with its line.
- **Toggling the checkbox, editing the title, or changing the date:** same ID, same row gets updated
  in place (this is the case the old scheme got wrong).
- **Deleting the line:** its ID no longer appears in this scan's `seen_source_ids` → soft-deleted.
- **Moving a task to a different file:** the ID vanishes from file A (soft-deleted) and a fresh line
  with no comment appears in file B, getting a *new* ID. This is an accepted limitation for v1 — true
  cross-file move-tracking needs a content-similarity heuristic that isn't worth the complexity yet.
  (Documented in the conflict table below so it isn't a silent surprise later.)

```rust
use regex::Regex;
use sha2::{Sha256, Digest};

const ID_COMMENT_PATTERN: &str = r"<!--sid:([A-Za-z0-9]{26})-->";

pub struct ParsedTask {
    pub title: String,
    pub status: String,           // "todo" | "done"
    pub due_date: Option<String>,
    pub source_id: Option<String>, // None => never seen before, needs a new ID + write-back
    pub raw_line: String,
}

pub fn parse_task_line(line: &str) -> Option<ParsedTask> {
    let task_re = Regex::new(r"^\s*-\s*\[([ xX])\]\s+(.*)$").unwrap();
    let caps = task_re.captures(line)?;

    let is_checked = &caps[1] != " ";
    let mut content = caps[2].to_string();
    let status = if is_checked { "done" } else { "todo" }.to_string();

    let id_re = Regex::new(ID_COMMENT_PATTERN).unwrap();
    let source_id = id_re.captures(&content).map(|m| format!("obsidian_{}", &m[1]));
    content = id_re.replace(&content, "").trim().to_string();

    let date_re = Regex::new(r"📅\s+(\d{4}-\d{2}-\d{2})").unwrap();
    let due_date = date_re.captures(&content).map(|m| {
        let date_str = m[1].to_string();
        content = date_re.replace(&content, "").trim().to_string();
        date_str
    });

    Some(ParsedTask { title: content, status, due_date, source_id, raw_line: line.to_string() })
}

/// Generates a new ID for a task line that has never been seen before.
/// Called once per line, the first time `parse_task_line` returns `source_id: None`.
pub fn generate_new_source_id() -> String {
    format!("obsidian_{}", ulid::Ulid::new().to_string())
}
```

**Write-back rule (unchanged from original draft, still applies):** read file bytes → locate the
target line → mutate only that line (append the `<!--sid:...-->` comment for new tasks, or update the
`date`/checkbox for calendar-driven edits) → write atomically via temp-file + rename. Never touch
anything outside the matched line.

**New task creation from calendar:** create file at `{vault}/{configured_folder}/{YYYY-MM-DD} {title}.md`
with a `- [ ] {title} <!--sid:{new_ulid}-->` line, so it round-trips through the same parser immediately.

**File watcher:** `notify-debouncer-full`, 1s debounce, dedicated sync thread with its own SQLite
connection (WAL mode allows concurrent access alongside the async MCP server's connection) — this part
of the original design was fine and is unchanged.

---

## 7. Notion Integration

**Auth:** OAuth 2.0. Redirect URI: `solstice://notion/callback`. Store the access token via the OS
keychain (`keyring` crate on desktop; Android Keystore via uniffi on mobile) — not in the SQLite DB.

**API base:** `https://api.notion.com/v1`, `Notion-Version: 2022-06-28`.

**Sync flow:**
1. Authenticate → store token.
2. `/v1/search` to list accessible databases.
3. User picks which databases to track (per-database config in `integration_metadata.config_data`).
4. Poll `/v1/databases/{id}/query` on each sync tick.
5. Map rows → `ScheduleItem { kind: Task }` via a configurable property mapper: date property → `start`/`end`,
   title property → `title`, select/status property → `status`, URL property → `url`.
6. On local edit, `PATCH /v1/pages/{id}` with only the changed properties.

**Per-database user settings:** date property name, title property name, event color, sync direction
(read-only | write-only | two-way).

**Conflict rule:** compare `ScheduleItem.updated_at` vs Notion's `last_edited_time`; higher timestamp
wins; log to `sync_log`.

---

## 8. Calendar Account Integration (Google / Outlook / CalDAV / ICS)

This is new in this revision — the original draft had no concept of "a calendar account with real
meetings on it," only Obsidian tasks. This section is what makes the app Morgen.so-like rather than
just an Obsidian-flavored to-do app.

**Recommended build order** (easiest → hardest, so the unified-calendar payoff shows up fast):

1. **ICS subscription** (read-only): fetch a `.ics` URL via `reqwest`, respect `Cache-Control`/`ETag`,
   parse with `ical` crate, expand RRULEs up to 2 years ahead, cache expansions in `calendar_event`.
   Handles `webcal://` by rewriting to `https://`. No auth needed — this alone unlocks "see my Google
   Calendar on the timeline" for any account, since Google/Outlook/iCloud all expose ICS subscription
   URLs even without OAuth.
2. **Generic CalDAV** (two-way, read/write): standard `PROPFIND`/`REPORT` against any CalDAV server
   (Fastmail, iCloud, self-hosted Radicale/Nextcloud, and Google/Outlook via their CalDAV endpoints).
   One implementation covers many providers because CalDAV is a standard, unlike Google/Microsoft's
   proprietary REST APIs.
3. **Google Calendar API** (two-way, native): OAuth 2.0, `https://www.googleapis.com/calendar/v3/`,
   incremental sync via `syncToken` to avoid re-fetching the whole calendar every poll.
4. **Microsoft Graph (Outlook/365)** (two-way, native): OAuth 2.0, `https://graph.microsoft.com/v1.0/me/events`,
   delta queries via `@odata.deltaLink`.

Each of these implements `CalendarProvider` from §3 and writes into `calendar_account` +
`calendar_event`, never into `task` — calendar meetings are not tasks, and shouldn't show up in the
task inbox or be draggable the same way a task is.

---

## 9. Simkl Integration

**Auth:** OAuth 2.0. Client ID via `--dart-define`-equivalent (`--cfg` / env var, see §13). Redirect
URI: `solstice://simkl/callback`.

**Endpoints:** `GET /sync/all-items/` (full watchlist), `GET /movies/{id}`, `GET /tv/{id}/episodes`,
`GET /anime/{id}/episodes`.

**Display:** movie → single all-day marker (🎬) on release date. TV/anime → all-day marker per episode,
grouped by show, collapsed to "N episodes" if more than 3 land on one day.

**Actions from calendar popup:** mark watched (`PATCH /sync/history`), open in Simkl (external link).

**Settings:** per-media-type show/hide toggle and custom color.

---

## 10. Music Releases (MusicBrainz)

**Default provider: MusicBrainz** — no API key, rate limit 1 req/sec.

```rust
#[async_trait::async_trait]
pub trait MusicReleaseProvider: Send + Sync {
    fn id(&self) -> &'static str;
    async fn search_artist(&self, query: &str) -> Result<Vec<ArtistResult>, ProviderError>;
    async fn upcoming_releases(&self, mbids: &[String]) -> Result<Vec<MusicRelease>, ProviderError>;
}
```

- Search: `GET musicbrainz.org/ws/2/artist?query={name}&fmt=json`
- Releases: `GET musicbrainz.org/ws/2/release?artist={mbid}&status=official&type=album|single|ep&fmt=json`,
  filtered to releases within the next 180 days.
- Display: 🎵 all-day marker; popup shows artist, title, type, format.
- **Swap guidance:** implement `MusicReleaseProvider` for Last.fm/Spotify/Deezer in a new module and
  register it — no other code changes needed, by design.

---

## 11. Sync Conflict Resolution Strategy

| Scenario | Resolution |
| :--- | :--- |
| Obsidian edits a task while the app also edited it | `updated_at` timestamp wins (last-write-wins). Upsert overwrites title/status/due_date. Logged to `sync_log`. |
| App creates a task; Obsidian independently has a different line | Impossible now that identity is comment-embedded (§6) rather than position-derived — IDs are disjoint by construction. |
| File deleted in Obsidian; app has time_blocks for those tasks | Orphaned tasks soft-deleted; `time_block` queries filter `is_deleted = 0`. A future archive view can surface these for recovery. |
| Task moved to a different Obsidian file | Old ID soft-deleted, new ID created independently (see §6 limitation). Manual re-link possible via UI. |
| Two calendar accounts report conflicting edits to the same synced event | Same last-write-wins rule applies to `calendar_event.updated_at`, compared against each provider's own "last modified" field. |
| Offline edits on multiple devices | Local-clock timestamps; latest `updated_at` wins on reconnect. Background reconciliation flags conflicts within a 5-second clock-skew window for manual review rather than silently picking one. |

---

## 12. Implementation Roadmap

The original roadmap scheduled 4 major subsystems (Rust core, Obsidian sync, MCP server, Tauri+Kotlin
UI) across 4-6 weeks for a solo developer — unrealistic, and it front-loaded UI work before the sync
engine was proven. This revision is a **sequential vertical slice**: each phase produces something
runnable and tested before the next one starts, and integration breadth is added incrementally rather
than all at once.

| Phase | Scope | Exit criteria |
| :--- | :--- | :--- |
| **0 — Core & schema** (Wk 1) | Rust workspace, SQLite schema + migrations, `task`/`time_block` CRUD | Unit tests pass against an in-memory/temp-file DB; no UI yet |
| **1 — Obsidian sync** (Wk 2) | File watcher, comment-embedded ID parser (§6), write-back | Editing/reordering/deleting tasks in a real vault produces correct DB state, verified by test fixtures |
| **2 — MCP server** (Wk 3) | 7 tools from §5 over `stdio` | Claude Code / OpenCode can list, add, update, and schedule tasks in a live session |
| **3 — ICS + CalDAV** (Wk 4-5) | Read-only ICS subscription, then two-way generic CalDAV | A Google Calendar exported as ICS, and a Fastmail/iCloud CalDAV account, both show real events on the timeline |
| **4 — Google & Outlook native** (Wk 6-7) | OAuth + native REST/Graph sync | Two-way sync confirmed against both providers' sandboxes |
| **5 — Notion** (Wk 8-9) | OAuth + property-mapped two-way sync | A tracked Notion database's rows appear and edit correctly |
| **6 — Simkl + MusicBrainz** (Wk 10) | Read-only release markers | Watchlist and followed-artist releases appear on the calendar |
| **7 — Tauri desktop UI** (Wk 11-13) | Port `calendar-task-planner.html`'s design tokens/interactions into React components, wired to the Rust core via Tauri commands (no more mock array) | Drag-and-drop, quick-add, and week view work against the real DB |
| **8 — Android client** (Wk 14-16) | Kotlin + uniffi-rs bindings, SAF vault access for Obsidian on Android | Feature parity with desktop for core scheduling + Obsidian |

---

## 13. Environment Variables

```bash
NOTION_CLIENT_ID=...
NOTION_CLIENT_SECRET=...
SIMKL_CLIENT_ID=...
SIMKL_CLIENT_SECRET=...
GOOGLE_CLIENT_ID=...
GOOGLE_CLIENT_SECRET=...
MICROSOFT_CLIENT_ID=...
MICROSOFT_CLIENT_SECRET=...
```

Stored in `.env` (gitignored), loaded at startup. OAuth tokens themselves are never written to `.env`
or to SQLite in plaintext — they go through the OS keychain (see §7).

---

## 14. Testing Strategy

| Crate | Required coverage | Test type |
| :--- | :--- | :--- |
| `core` (schema, CRUD, aggregator) | ≥ 80% | Unit + in-memory SQLite |
| `obsidian` | ≥ 75% | Unit + temp-filesystem fixtures, including reorder/edit/delete regression cases from §6 |
| `notion`, `caldav`, `google_calendar`, `outlook`, `simkl`, `musicbrainz` | ≥ 70% | Unit + mocked HTTP |
| `mcp` | ≥ 75% | Integration test driving the stdio tool router directly |
| Tauri/React UI | ≥ 60% | Component tests; golden-image tests optional |

---

## 15. Known Constraints & Decisions

| Decision | Rationale |
| :--- | :--- |
| Rust (not Flutter) for the core | One implementation shared by desktop, mobile, and the MCP server — the earlier Flutter draft would have meant reimplementing sync/conflict logic in Dart with no code sharing to the agent-facing MCP server. |
| Riverpod-style provider pattern kept, in Rust | The `CalendarProvider`/`ProviderRegistry` abstraction from the (now-retired) Flutter plan was sound design — it's carried over as a Rust trait rather than thrown out. |
| SQLite over anything else | Single source of truth across offline clients; supports the joins needed to merge tasks/events/releases. |
| Comment-embedded Obsidian IDs, not path+line hashing | The original hash scheme broke identity on any edit above a task line; embedding the ID in the line itself makes identity survive reordering and editing (§6). |
| ICS/CalDAV built before native Google/Outlook APIs | Same protocol effort covers many providers at once and needs no OAuth approval process to start testing. |
| Calendar events and tasks are different tables | A Google Calendar meeting isn't a to-do item and shouldn't appear in the task inbox — conflating them was a gap in the original schema. |
| Last-write-wins conflict resolution, with a sync_log | Simple to implement; full log gives the user an audit trail and a manual-override path later. |
| MusicBrainz over Spotify for release data | No API key required, open data; swappable later via `MusicReleaseProvider`. |
