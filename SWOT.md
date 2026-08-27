# SWOT Analysis: Gore

> *Strategic analysis of internal strengths/weaknesses and external opportunities/threats.*

## Executive Summary

Gore enters a fragmented productivity tool landscape where users manage calendars, tasks, and media releases across 5+ disconnected apps. Its offline-first, Rust-powered, local-only architecture fills a gap that cloud-dependent aggregators leave open. The primary risk is scope — 8 providers is ambitious for a solo project. Narrowing initial scope and shipping incrementally is the key strategic lever.

---

## 1. Strengths

| Strength | Evidence & Rationale |
|---|---|
| Offline-first architecture | SQLite local cache. No dependency on cloud services. Works anywhere. |
| Rust performance and safety | Memory-safe, zero-cost abstractions, fast startup. Ideal for a desktop app. |
| Multi-provider unification | 8 provider types out of the box. No competitor covers calendar + tasks + media in one app. |
| Privacy-respecting | All data local. No telemetry, no cloud account required. Open-source auditable. |
| Obsidian ecosystem integration | Direct filesystem integration — no API, no rate limits. Taps into growing Obsidian user base. |

---

## 2. Weaknesses

| Weakness | Evidence & Rationale |
|---|---|
| Solo developer | Bus factor of 1. Feature velocity limited. No redundancy. |
| Broad provider scope | 8 providers with 5 OAuth2 flows is a large integration surface. Maintenance burden grows with each provider. |
| No macOS support | Leaves out a significant developer/power-user demographic. |
| Tauri mobile immaturity | Android support in Tauri is still evolving. Phase 3 timeline uncertain. |
| First desktop app | No prior Tauri/shipped-desktop-app track record. Learning curve included. |

---

## 3. Opportunities

| Opportunity | Market Evidence & Strategic Fit |
|---|---|
| Fragmented productivity market | Users average 4+ productivity apps. Unification is a clear value prop. No dominant local-first aggregator. |
| Obsidian plugin ecosystem | Obsidian users are power users who value local-first tools. Tasks plugin has 100k+ downloads. |
| Privacy-conscious trend | Growing backlash against cloud-dependent tools. Local-first movement gaining momentum (Anytype, Logseq, Actual Budget). |
| Self-hosted media ecosystem | Sonarr/Radarr users are technical, value integration. No tool combines media releases with real calendar events. |
| Open-source sustainability | GitHub Sponsors, Polar.sh — viable funding for open-source tools without going SaaS. |

---

## 4. Threats

| Threat | Source & Implication |
|---|---|
| Provider API changes | Google, Microsoft deprecate/change APIs. Each breakage requires urgent fix. |
| Competitor entry | Notion Calendar, Fantastical, Morgen already aggregate calendars. Could expand to tasks. |
| Scope creep | 8 providers + 3 platforms risks never shipping. Need ruthless prioritization. |
| OAuth2 complexity | Each provider has different OAuth2 quirks. Token refresh, scope changes, quota limits — ongoing maintenance. |
| Tauri ecosystem changes | Tauri v2 is still maturing. Breaking changes, plugin compatibility risks. |

---

## 5. Strategic Implications

### 5.1 Leveraging Strengths to Capture Opportunities

1. Ship core 3-provider MVP (Obsidian Tasks + Google Calendar + Sonarr/Radarr) to Obsidian community — fastest path to users.
2. Open-source from day one to attract contributors and build trust with privacy-conscious users.
3. Position as "the local-first Fantastical" — leverage Rust performance narrative in marketing.

### 5.2 Mitigating Weaknesses and Threats

| Weakness/Threat | Mitigation Action |
|---|---|
| Solo developer | Open-source, clear contribution guide, modular provider architecture for community contributions |
| Broad provider scope | Phase providers: ship 3 core first, add 5 more incrementally |
| Provider API changes | Version-pin API endpoints, integration tests per provider, semantic versioning |
| No macOS | Add macOS in Phase 2 if demand warrants. Tauri supports macOS — mostly testing effort. |
| OAuth2 complexity | Use well-maintained OAuth2 Rust crates. Abstract OAuth flow to minimize per-provider boilerplate. |

### 5.3 Go-to-Market Recommendations

| Target Segment | Value Proposition | Channel | Pricing Model |
|---|---|---|---|
| Obsidian power users | Unify Obsidian Tasks with external calendars | Obsidian forums, Discord, Reddit r/ObsidianMD | Free / open-source |
| Self-hosted media users | See Sonarr/Radarr releases alongside real calendar | Reddit r/selfhosted, r/sonarr, r/radarr | Free / open-source |
| Privacy advocates | Local-first, no cloud, no tracking | Hacker News, r/privacy, r/rust | Free / open-source |
| Developers | GitHub Issues + Todoist + calendars in one view | GitHub trending, r/rust, dev.to | Free / open-source |

---

## 6. TOWS Matrix

### Grow — Strengths → Opportunities (S+O)

- Use Obsidian Tasks filesystem integration (strength) to target Obsidian community (opportunity) as launch audience.
- Use Rust performance (strength) to differentiate in the privacy-conscious local-first market (opportunity).

### Improve — Fix Weaknesses → Unlock Opportunities (W+O)

- Open-source and modular provider architecture (fix: solo dev weakness) to attract community contributors and expand provider coverage (opportunity).
- Add macOS support (fix: platform gap) to reach developer market fully (opportunity).

### Defend — Strengths → Counter Threats (S+T)

- Local-first architecture (strength) insulates against cloud API deprecation and competitor cloud lock-in (threats).
- Modular provider design (strength) limits blast radius of individual API changes (threat).

### Pivot — Address Weaknesses → Avoid Threats (W+T)

- Narrow Phase 1 scope to 3 core providers (fix: broad scope) to avoid never-shipping risk (threat).
- Abstract OAuth2 behind a shared library (fix: complexity) to reduce per-provider maintenance (threat).

---

## 7. Sources

- Obsidian Tasks plugin: https://publish.obsidian.md/tasks
- Tauri v2: https://v2.tauri.app
- Svelte: https://svelte.dev
