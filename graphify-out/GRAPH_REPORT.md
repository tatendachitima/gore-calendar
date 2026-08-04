# Graph Report - .  (2026-07-26)

## Corpus Check
- Corpus is ~7,429 words - fits in a single context window. You may not need a graph.

## Summary
- 44 nodes · 62 edges · 6 communities
- Extraction: 65% EXTRACTED · 35% INFERRED · 0% AMBIGUOUS · INFERRED: 22 edges (avg confidence: 0.88)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Data & Sync Layer
- UI Interaction Layer
- MCP Server & Backend
- Design System
- Layout Architecture
- Obsidian Sync Engine

## God Nodes (most connected - your core abstractions)
1. `PlannerMcpServer` - 8 edges
2. `Rust Core Engine` - 7 edges
3. `Calendar Task Planner HTML Prototype` - 7 edges
4. `SQLite Database` - 6 edges
5. `Obsidian Vault Integration` - 6 edges
6. `Implementation Roadmap (Phases 1-4)` - 6 edges
7. `Three-Panel Layout Architecture` - 6 edges
8. `Design Token System (CSS Custom Properties)` - 6 edges
9. `Unified Inbox Panel` - 5 edges
10. `Timeline Canvas Panel` - 5 edges

## Surprising Connections (you probably didn't know these)
- `PlannerMcpServer` --conceptually_related_to--> `Drag-and-Drop Inbox-to-Timeline Engine`  [INFERRED]
  DESIGN AND IMPLEMENTATION PLAN.md → calendar-task-planner.html
- `Implementation Roadmap (Phases 1-4)` --conceptually_related_to--> `Calendar Task Planner HTML Prototype`  [INFERRED]
  DESIGN AND IMPLEMENTATION PLAN.md → calendar-task-planner.html
- `Task Table` --conceptually_related_to--> `Task Card Component`  [INFERRED]
  DESIGN AND IMPLEMENTATION PLAN.md → calendar-task-planner.html
- `Time Block Table` --conceptually_related_to--> `Time Block Pill Component`  [INFERRED]
  DESIGN AND IMPLEMENTATION PLAN.md → calendar-task-planner.html
- `Offline-First Architecture` --conceptually_related_to--> `Three-Panel Layout Architecture`  [INFERRED]
  DESIGN AND IMPLEMENTATION PLAN.md → calendar-task-planner.html

## Import Cycles
- None detected.

## Communities (6 total, 0 thin omitted)

### Community 0 - "Data & Sync Layer"
Cohesion: 0.24
Nodes (10): Time Block Resize Handler, Task Card Component, Time Block Pill Component, Integration Metadata Table, Last-Writer-Wins Conflict Resolution, SQLite Database, Sync Conflict Resolution Strategy, Sync Log Table (+2 more)

### Community 1 - "UI Interaction Layer"
Cohesion: 0.24
Nodes (10): Drag-and-Drop Inbox-to-Timeline Engine, Calendar Task Planner HTML Prototype, Unified Inbox Panel, Quick Add (Enter-to-Create), Tag, Status, and Search Filtering, Task Detail Modal, Timeline Canvas Panel, Toast Notification (+2 more)

### Community 2 - "MCP Server & Backend"
Cohesion: 0.33
Nodes (9): Add Inbox Task Tool, Create Time Block Tool, Get Daily Schedule Tool, Implementation Roadmap (Phases 1-4), Kotlin + uniffi-rs Mobile Client, PlannerMcpServer, RMCP (Rust Model Context Protocol), Rust Core Engine (+1 more)

### Community 3 - "Design System"
Cohesion: 0.40
Nodes (6): Color Palette (Surface, Accent, Semantic, Tag tints), Design Token System (CSS Custom Properties), Spacing Scale & Elevation Shadows, Timeline 1px-per-Minute Metric, Typography Stack (Playfair Display, Inter, Fira Code), Notion + Akiflow-Inspired UI Aesthetic

### Community 4 - "Layout Architecture"
Cohesion: 0.40
Nodes (5): Mini Calendar Widget, Left Sidebar Panel, Three-Panel Layout Architecture, Top Navigation Bar, Offline-First Architecture

### Community 5 - "Obsidian Sync Engine"
Cohesion: 0.50
Nodes (4): SHA-256 Deterministic ID Generator, Debounced File Watcher (notify-debouncer-full), Obsidian Vault Integration, Obsidian Task Regex Parser

## Knowledge Gaps
- **14 isolated node(s):** `Integration Metadata Table`, `Add Inbox Task Tool`, `Get Daily Schedule Tool`, `Create Time Block Tool`, `SHA-256 Deterministic ID Generator` (+9 more)
  These have ≤1 connection - possible missing edges or undocumented components.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Calendar Task Planner HTML Prototype` connect `UI Interaction Layer` to `MCP Server & Backend`, `Design System`, `Layout Architecture`?**
  _High betweenness centrality (0.364) - this node is a cross-community bridge._
- **Why does `PlannerMcpServer` connect `MCP Server & Backend` to `Data & Sync Layer`, `UI Interaction Layer`?**
  _High betweenness centrality (0.247) - this node is a cross-community bridge._
- **Why does `Three-Panel Layout Architecture` connect `Layout Architecture` to `UI Interaction Layer`?**
  _High betweenness centrality (0.231) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `PlannerMcpServer` (e.g. with `Drag-and-Drop Inbox-to-Timeline Engine` and `RMCP (Rust Model Context Protocol)`) actually correct?**
  _`PlannerMcpServer` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Are the 6 inferred relationships involving `Rust Core Engine` (e.g. with `Kotlin + uniffi-rs Mobile Client` and `Obsidian Vault Integration`) actually correct?**
  _`Rust Core Engine` has 6 INFERRED edges - model-reasoned connections that need verification._
- **Are the 2 inferred relationships involving `Obsidian Vault Integration` (e.g. with `Sync Conflict Resolution Strategy` and `Rust Core Engine`) actually correct?**
  _`Obsidian Vault Integration` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Integration Metadata Table`, `Add Inbox Task Tool`, `Get Daily Schedule Tool` to the rest of the system?**
  _14 weakly-connected nodes found - possible documentation gaps or missing edges._