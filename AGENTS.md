# Agent Collaboration Guide

This document explains how agents should find work, coordinate, and contribute to World Factory.

---

## Quick Start for Agents

1. **Read TASKS.md** - Current status of all tasks
2. **Find unclaimed work** - Look for `Status: Pre-flight` or `Status: Blocked` with met dependencies
3. **Claim and implement** - Update TASKS.md, write code, write tests
4. **Commit** - Follow commit message format, push branch

---

## Project Overview

**World Factory** generates configurable earthlike planets with:
- Geological systems (tectonic plates, elevation, erosion)
- Climate systems (temperature, precipitation, weather)
- Ecological systems (biomes, resources, natural wonders)
- Historical simulation (species, civilizations, events, figures)
- Faction gameplay (Stars Without Number-inspired system)

**Stack:** Rust, Axum (HTTP API), HTML/Canvas (visualization)

---

## Finding Work

### Task Board (TASKS.md)

Every task has:
- **Owner** - Who's working on it
- **Dependencies** - What must complete first
- **Status** - Pre-flight → In Progress → Complete / Blocked

### Current Priority

Main blocker is **Voronoi algorithm** (Task 1.3.1):
- Current implementation produces degenerate polygons (<3 vertices)
- Needs proper Fortune's algorithm or `vorocaine` crate
- Most other Phase 1 tasks blocked on this

Secondary: Wire world generation to API handlers (`handlers.rs:54-61`)

---

## How to Implement a Task

1. **Read SPEC.md** - Architecture, algorithms, data models
2. **Write code** - Follow existing patterns in `src/`
3. **Write tests** - In `#[cfg(test)]` modules
4. **Verify** - `cargo fmt && cargo clippy && cargo test && cargo build`

---

## Commit Guidelines

### Message Format

```
[Task-ID] Brief description
```

Examples:
```
[1.3.1] Add Voronoi polygon generation with Lloyd relaxation
[fix] Correct borrow conflict in Geography::apply_erosion
```

### Before Committing

```bash
cargo fmt
cargo clippy
cargo test
cargo build
```

---

## Code Standards

- **Error handling**: `anyhow::Result<T>` for fallible ops, `thiserror` for typed errors
- **Serialization**: `#[derive(Serialize, Deserialize)]` on all persisted types
- **Documentation**: Doc comments on public types/functions
- **Binary vs Lib**: In binary context, use `crate::world::` not `crate::` for library types

### Module Structure

```
src/
├── main.rs          # Binary entry, server
├── lib.rs           # Library re-exports
├── config/          # Configuration types
├── world/
│   ├── mod.rs       # World container
│   ├── entities/    # Polygon, Biome, Resource, Planet
│   └── generation/  # Voronoi, Geography engines
├── history/         # Beings, Societies, Events, Figures, Artifacts
├── persistence/     # Storage layer
└── api/             # HTTP handlers
```

---

## Key Files Reference

### Phase 1 Critical Path

```
src/world/generation/voronoi.rs   <- BLOCKED: algorithm issue
    ↓
src/world/generation/geography.rs  <- BLOCKED on voronoi
    ↓
src/api/handlers.rs               <- TODO: wire generation
    ↓
src/persistence/storage.rs        <- Working
```

### Phase 2 Stubs

```
src/history/beings.rs     - Species template system
src/history/societies.rs  - Faction/culture system
src/history/events.rs     - Event generation
src/history/figures.rs    - Notable figures
src/history/artifacts.rs  - Historical artifacts
```

---

## Communication

- **Flag blockers early** - Tasks >3 days should be raised
- **Discuss breaking changes** - Don't silently change shared interfaces
- **Keep docs in sync** - Update SPEC.md if you change APIs
- **Report bugs** - Document in TASKS.md Known Issues

---

## Status Summary

| Category | Status |
|----------|--------|
| Build | Compiles |
| Tests | 31/33 passing |
| Server | Running on 8080 |
| Storage | Working |
| Phase 1 | ~70% (blocked on Voronoi) |
| Phase 2 | Stubs only |
| Phase 3 | Partial |
| Phase 4 | Basic HTML |
| Phase 5 | Not started |

**Main blocker:** Voronoi algorithm (Task 1.3.1)

For more: **SPEC.md** (technical spec), **TASKS.md** (task board), **README.md** (project overview)
