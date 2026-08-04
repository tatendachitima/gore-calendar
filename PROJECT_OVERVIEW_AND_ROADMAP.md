# Solstice: Project Overview and Roadmap

## Project Overview

**Solstice** is an offline-first, cross-platform calendar and task planner designed to unify your scattered life. Its primary goal is to bring together calendar events from various providers, tasks from different systems, and personal media release tracking into one seamless, minimalist timeline.

Whether you're managing meetings across multiple Google and Outlook accounts, tracking actionable to-dos in Obsidian and Notion, or simply waiting for the next episode of your favorite show, Solstice consolidates everything into a single, easily digestible view. Designed with a robust Rust core, it is blazing fast, memory-safe, and runs natively across Windows, Linux, and Android.

## Key Feature Set

Solstice is built around four core capabilities:

### 1. Unified Calendar Accounts
Say goodbye to context-switching between different calendar apps. Solstice pulls all your external calendar events into one unified timeline. 
*   **Supported Platforms:** Google Calendar, Microsoft Outlook / Office 365, generic CalDAV (like Fastmail, iCloud, Nextcloud), and any read-only `.ics` calendar subscriptions.
*   **Two-Way Sync:** Where permitted by the provider, you can not only read but also edit and create events directly from Solstice.

### 2. Unified Task Inbox
Solstice aggregates your to-do items from the various tools you already use, allowing you to drag them directly onto your calendar as time blocks.
*   **Supported Sources:** Manual local entry, Obsidian vaults, and Notion databases.
*   **Robust Syncing:** Intelligent synchronization ensures that if you check off a task in Obsidian or update its status in Notion, the change reflects in Solstice—and vice versa.

### 3. Media Release Tracking
Keep track of upcoming releases without cluttering your main calendar with tasks. Solstice uses lightweight, read-only "all-day markers" to notify you of:
*   **TV, Anime, and Movies:** Via Simkl integration.
*   **Music Releases:** Albums, EPs, and singles from your followed artists via MusicBrainz.

### 4. Native AI Agent Integration (MCP Server)
Solstice is built for the AI era. It features a built-in Model Context Protocol (MCP) server, meaning AI coding assistants (like Claude Code) can securely read your daily schedule and automatically create, update, or schedule tasks for you directly through the app.

---

## Technical Architecture

*   **Core Engine:** Written in **Rust** for maximum performance, safety, and code reusability across all platforms.
*   **Database:** Local **SQLite** for offline-first, lightning-fast queries and data persistence.
*   **Desktop Client (Windows/Linux):** Built with **Tauri** and **React/TypeScript**, offering a web-tech UI over a secure, native backend.
*   **Mobile Client (Android):** Built natively with **Kotlin**, integrating the shared Rust core via **uniffi-rs**.

---

## Project Roadmap

The development of Solstice is structured in a sequential, vertical slice methodology. Each phase produces a fully testable, functioning milestone before moving on to the next.

### Phase 0: Core Foundation
*   **Goal:** Establish the Rust workspace, database schema, and fundamental CRUD operations for tasks and time blocks.
*   **Outcome:** A robust, tested back-end logic layer ready to accept external integrations.

### Phase 1: Obsidian Synchronization
*   **Goal:** Implement file-watching and bi-directional syncing with local Obsidian vaults.
*   **Outcome:** Tasks created or edited in Obsidian are seamlessly reflected in the Solstice database, and vice versa.

### Phase 2: AI Agent Protocol (MCP Server)
*   **Goal:** Expose core scheduling functions to AI agents via standard I/O.
*   **Outcome:** AI assistants can list, add, update, and schedule tasks within the active user session.

### Phase 3: CalDAV & ICS Integration
*   **Goal:** Add support for read-only calendar subscriptions (.ics) and standard two-way CalDAV protocols.
*   **Outcome:** The timeline begins displaying real calendar events from services like iCloud, Fastmail, and basic calendar exports.

### Phase 4: Google Calendar & Outlook Native Integrations
*   **Goal:** Implement secure OAuth 2.0 flows and native REST/Graph API syncing for major providers.
*   **Outcome:** Full two-way synchronization with Google Calendar and Microsoft Outlook accounts.

### Phase 5: Notion Integration
*   **Goal:** Connect Notion databases using OAuth and property-mapped syncing.
*   **Outcome:** Rows in connected Notion databases appear as manageable tasks in the Solstice inbox.

### Phase 6: Media Release Markers
*   **Goal:** Integrate Simkl and MusicBrainz for read-only release tracking.
*   **Outcome:** Upcoming movie, TV, and music releases appear as subtle, all-day markers on the calendar.

### Phase 7: Desktop UI Construction
*   **Goal:** Build the React-based frontend using the Tauri framework.
*   **Outcome:** A fully functional, minimalist, drag-and-drop calendar and task planner for Windows and Linux.

### Phase 8: Mobile Client (Android)
*   **Goal:** Develop the native Android client using Kotlin and the shared Rust core.
*   **Outcome:** A feature-complete mobile experience with full access to local vaults and unified schedules.
