# Solstice

Offline-first calendar and task planner. Rust core, Tauri desktop (Windows/Linux), Kotlin/uniffi-rs
Android client, native MCP server for AI agents.

Full architecture, schema, and phased roadmap: see [`DESIGN AND IMPLEMENTATION PLAN.md`](./DESIGN%20AND%20IMPLEMENTATION%20PLAN.md).

## Layout

```
core/                         Rust core crate (schema, CRUD, Obsidian sync, MCP server, provider stubs)
calendar-task-planner.html    Standalone UI/interaction prototype (design reference for the future
                               Tauri + React port in Phase 7 -- not wired to any backend)
```

## Status

Phase 0-2 (schema, CRUD, Obsidian sync, MCP server) are scaffolded in `core/` but **not yet compiled or
tested** — no Rust toolchain was available in the environment this was written in. Before building on
top of it:

```bash
cd core
cargo build
cargo test
```

Fix whatever the compiler flags (crate versions in `core/Cargo.toml` are best-effort, especially `rmcp`
which moves fast) before starting Phase 3.
