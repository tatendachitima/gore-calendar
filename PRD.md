---
title: PRD - Gore
tags:
  - prd
  - product-requirements
aliases:
  - Gore PRD
  - Product Requirements Document
status: draft
version: 0.1
date: 2026-08-03
---

# Product Requirements Document — Gore

> [!info] Scope of this document
> This PRD is the **formal requirements layer** — goals, personas, functional/non-functional requirements, acceptance criteria, success metrics, and scope boundaries.
> - Vision, feature set, roadmap → [[Project Overview - Gore]]
> - Architecture, data model, tech stack, implementation → [[Implementation Plan - Gore]]
> - Business model, customer segments, revenue → [[Business Model Canvas - Gore]]
> - Market context, competitive landscape, strategic risk → [[SWOT - Gore]]

## 1. Problem Statement

Users with scattered digital lives juggle multiple calendar accounts (Google, Outlook, iCloud), task systems (Obsidian, Notion, Todoist, GitHub), and media release trackers (Sonarr/Radarr). Checking what's happening today requires opening 5+ apps. No single tool pulls all of these together into one view. Existing aggregators are cloud-dependent, privacy-invasive, or limited to one domain (calendar-only, task-only). A local-first, privacy-respecting unified timeline does not exist.

## 2. Goals

1. Unify calendar events from Google, Outlook, iCloud/CalDAV, and local .ics files into one view.
2. Aggregate tasks from Obsidian Tasks, Notion, Todoist, and GitHub Issues.
3. Track media releases from Sonarr (TV) and Radarr (movies), plus manually-tracked books, albums, and games.
4. Provide a hybrid timeline: calendar grid (month/week/day) with toggle to vertical feed.
5. Support full read-write: create and edit entries within Gore, sync back to source systems.
6. Work fully offline with local SQLite cache. Sync when connected.
7. Run natively on Windows and Linux (Phase 1), Android (Phase 3).

## 3. Non-Goals / Out of Scope

*Explicitly not building — to prevent scope creep.*

- macOS support (not in Phase 1-2)
- iOS support (not planned)
- Cloud sync service (local-only)
- AI-powered scheduling or suggestions
- Team/collaborative features
- Email client or messaging integration
- Native calendar server (not replacing Google/Outlook — aggregating them)

## 4. Personas

| Persona | Context | Primary needs |
|---|---|---|
| Power User | Multiple Google accounts, Obsidian vault, Notion workspace, Sonarr/Radarr | Single view of everything, offline access, no vendor lock-in |
| Developer | GitHub Issues, Todoist, multiple calendars, terminal-heavy workflow | Fast, keyboard-driven, open-source, local-first |
| Media Tracker | Sonarr/Radarr user, watches release calendars | See upcoming episodes alongside real calendar events |
| Privacy Advocate | Avoids cloud aggregators, wants local data | All data on device, no accounts required, open-source auditable |

## 5. Functional Requirements

### 5.1 Calendar Unification

**Requirement:** Pull, display, and sync calendar events from multiple providers.

- [ ] Google Calendar: OAuth2, multiple accounts, per-calendar color
- [ ] Outlook/M365: OAuth2 via Microsoft Graph, shared calendars
- [ ] iCloud/CalDAV: app-specific password, configurable server URL
- [ ] Local .ics: file watcher on directory, auto-import
- [ ] Create/edit/delete events from Gore, write back to source provider

### 5.2 Task Aggregation

**Requirement:** Pull, display, and sync tasks from multiple systems.

- [ ] Obsidian Tasks: filesystem watcher, parse `- [ ]` + Tasks plugin syntax (`📅`, `⏫`, `✅`), write back to .md files
- [ ] Notion: per-database task sources, OAuth2
- [ ] Todoist: projects as groups, labels as tags, full sync
- [ ] GitHub Issues: filter by assignee, multiple repos
- [ ] Create/edit tasks from Gore, write back to source provider

### 5.3 Media Release Tracking

**Requirement:** Display upcoming media releases.

- [ ] Sonarr: poll calendar endpoint, merge into timeline
- [ ] Radarr: poll calendar endpoint, merge into timeline
- [ ] Manual tracking: add books, albums, games with release dates
- [ ] Visual distinction: amber color, type badge (TV/Movie/Album/Book/Game)

### 5.4 Hybrid Timeline View

**Requirement:** Two view modes for the unified timeline.

- [ ] Month grid: traditional calendar with colored dots per entry type
- [ ] Week grid: 7-column view with time slots, event durations visible
- [ ] Day grid: single-day expanded view
- [ ] Feed: vertical chronological list, grouped by date, compact cards
- [ ] Toggle between grid and feed via sidebar button
- [ ] Entry detail panel (toggleable): shows full entry info, allows editing

### 5.5 Entry Creation & Editing

**Requirement:** Create and edit entries within Gore.

- [ ] New entry form: select type (event/task/media), fill details, choose target provider
- [ ] Edit existing entry: modify fields, save back to source
- [ ] Delete entry: confirm, remove from source
- [ ] Local-only entries: created in Gore when no provider selected, remain in SQLite

### 5.6 Settings & Account Management

**Requirement:** Manage providers, preferences, and data.

- [ ] Accounts page: add/remove/connect providers, per-provider sync status
- [ ] General settings: sync interval, default view, theme (light/dark/system)
- [ ] About page: version, changelog, data export
- [ ] OAuth token management: encrypt at rest, refresh on expiry, re-auth prompt

## 6. Non-Functional Requirements

| Category | Requirement |
|---|---|
| **Performance** | App launches in <2s. Timeline renders <200ms for 1000 entries. Sync runs in background without UI freeze. |
| **Security** | OAuth tokens encrypted at rest. No plaintext credentials stored. Local-only data — nothing sent to cloud unless syncing to a provider. |
| **Reliability** | Graceful degradation when offline. Sync retries with exponential backoff. No data loss on crash (SQLite WAL mode). |
| **Accessibility** | Keyboard navigable. Screen reader compatible. High-contrast theme option. |
| **Cross-platform** | Windows 10+, Linux (AppImage/deb), Android (Phase 3). Consistent UX across platforms. |

## 7. Success Metrics

| Metric | Target |
|---|---|
| Providers syncing successfully on first launch | 100% of configured providers |
| Offline functionality | All views work with zero network after initial sync |
| Sync write-back accuracy | 100% of edits reflected in source system within one sync cycle |
| App launch time | <2s cold start |
| User can add a provider | <5 minutes from opening settings to first sync complete |

## 8. Risks & Dependencies

- **OAuth2 app registration:** Requires developer accounts for Google, Microsoft, Notion. API quota limits may apply at scale.
- **CalDAV compatibility:** iCloud CalDAV known to have quirks. Generic CalDAV servers vary in implementation quality.
- **Obsidian Tasks syntax changes:** Dependent on Tasks plugin maintaining stable syntax. Need to monitor upstream changes.
- **Sonarr/Radarr API stability:** Local API is stable but not versioned. Breaking changes possible.
- **Tauri mobile maturity:** Android support in Tauri is still evolving. May need to pivot to alternative for Phase 3.
- **Single developer risk:** Solo project — bus factor of 1. Open-source to mitigate.

## 9. Open Questions

- Notification system scope: per-entry reminders, daily digest, or both?
- Recurring task support: Obsidian Tasks recurrence rules — parse or delegate to provider?
- Encryption method for OAuth tokens: OS keyring vs file-based encryption?
- Android UI: adapt Svelte desktop UI or build separate mobile UI?

## 10. References

- [[Project Overview - Gore]]
- [[Implementation Plan - Gore]]
- [[Business Model Canvas - Gore]]
- [[SWOT - Gore]]
