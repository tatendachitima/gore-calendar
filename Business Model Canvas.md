# Business Model Canvas: Gore

> Standard 9-block canvas. Fill fast, leave gaps, iterate as you learn — this is a **thinking tool**, not a report.

## 1. Value Propositions

*What unique value do we deliver? What problem are we solving?*

**Main statement:**
A single, offline-first timeline that unifies every calendar, task list, and media release tracker into one fast, native app.

**Segment-specific:**
- **Power users with scattered tools:** Stop switching between Google Calendar, Outlook, Obsidian, Notion, Todoist, GitHub, and Sonarr/Radarr. One view, everything in sync.
- **Offline workers / travelers:** Full functionality without internet. Syncs when connected. No "loading" states, no data loss.
- **Privacy-conscious users:** All data stays local. No cloud service, no telemetry, no account required.

## 2. Customer Segments

*Who are we creating value for? Who are our most important customers?*

- Individual power users managing multiple calendar and task systems
- Developers and knowledge workers with scattered workflows (Obsidian, Notion, GitHub, Todoist)
- Media enthusiasts tracking releases via Sonarr/Radarr
- Privacy-conscious users who want local-first tools
- Offline workers (field work, travel, unreliable internet)

## 3. Channels

*How do we reach our customer segments?*

**Primary (launch focus):**
- GitHub releases (open-source distribution)
- Personal website / landing page
- Obsidian community forums and Discord

**Secondary (post-launch):**
- Package managers (winget, Homebrew, apt, AUR)
- Developer communities (Hacker News, Reddit r/rust, r/selfhosted)
- YouTube demos and tutorials

## 4. Customer Relationships

*What relationship does each customer segment expect?*

- Self-service: documentation, README, setup guide
- Community: GitHub issues, discussions, Discord
- Transparent roadmap: public project board, changelog

## 5. Revenue Streams

*For what value are customers willing to pay?*

- Free and open-source (FOSS) — no direct revenue planned
- Potential future: donation model (GitHub Sponsors, Ko-fi, Patreon)
- Potential future: managed sync service for teams (optional paid tier)

## 6. Key Resources

*What key resources do our value propositions require?*

- Rust expertise (core engine, sync modules, SQLite)
- Svelte/Tauri expertise (frontend, desktop packaging)
- OAuth2 integration knowledge (Google, Microsoft, Notion, Todoist, GitHub APIs)
- CalDAV protocol knowledge
- Obsidian Tasks plugin syntax knowledge
- Sonarr/Radarr API knowledge

## 7. Key Activities

*What key activities do our value propositions require?*

- Building and maintaining provider sync modules (8 providers initially)
- Developing the Svelte hybrid timeline UI
- Testing across Windows and Linux
- Managing OAuth2 app registrations and API quota limits
- Community engagement and issue triage

## 8. Key Partners

*Who are our key partners and suppliers?*

- Google (Calendar API, OAuth2)
- Microsoft (Graph API, OAuth2)
- Notion (API, OAuth2)
- Todoist (REST API)
- GitHub (Issues API)
- Obsidian Tasks plugin (syntax spec, community)

## 9. Cost Structure

*What are the most important costs inherent in our business model?*

- Developer time (primary cost — solo project)
- Code signing certificates (Windows, eventually macOS)
- Domain and hosting (landing page / docs)
- API quota costs (minimal for single-user, scales with user base)
- Testing devices (Linux VMs, Android device for Phase 3)
