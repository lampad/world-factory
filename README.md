# World Factory

Procedural world and history generation system. Generate configurable earthlike planets with geological, climatic, and ecological systems; simulate pre-history; track historical events and notable figures; support configurable "being" species with templated behaviors.

## Project Status

**Branch:** `main` (Phase 1 infrastructure - see `phase-1` branch for fixes)

| Component | Status |
|-----------|--------|
| Build | Compiles |
| Tests | 31/33 passing (2 Voronoi-related) |
| Server | Runs on port 8080 |
| Storage | Working (.wfw tarball format) |
| API | Basic CRUD endpoints |

### Known Issues

1. **Voronoi algorithm** (`src/world/generation/voronoi.rs`) - `compute_voronoi_cell_edges()` produces degenerate polygons (<3 vertices). See `phase-1` branch for fix.

2. **World generation not wired** (`src/api/handlers.rs:54-61`) - API handlers create empty mesh.

---

## Quick Start

```bash
# Install Rust via mise
mise install rust

# Verify
cargo --version

# Build
cargo build

# Test
cargo test

# Run server
cargo run
```

Server at `http://localhost:8080`.

### Generate a World

```bash
curl -X POST http://localhost:8080/api/worlds \
  -H "Content-Type: application/json" \
  -d '{"name": "test-world", "config": {}}'

curl http://localhost:8080/api/worlds
```

---

## Project Structure

```
├── SPEC.md              # Full technical specification
├── TASKS.md             # Task breakdown with owner/dependency tracking
├── README.md            # This file
├── AGENTS.md            # Agent collaboration guide
├── Cargo.toml
├── src/
│   ├── main.rs          # Entry point, Axum server on port 8080
│   ├── lib.rs           # Library re-exports
│   ├── config/          # Configuration types
│   ├── world/
│   │   ├── mod.rs       # World type
│   │   ├── entities/    # Polygon, Biome, Resource, Planet
│   │   └── generation/  # Voronoi, Geography engines
│   ├── history/         # Phase 2 stubs
│   ├── persistence/     # Storage layer
│   └── api/             # HTTP handlers
└── web/
    └── index.html       # Canvas visualization
```

---

## For Contributing Agents

### Finding Work

1. Read **TASKS.md** - Every task has Owner, Dependencies, Status
2. Find unclaimed work - `Status: Pre-flight` or `Status: Blocked` with met dependencies
3. Claim it - Set `Owner: your-name`, `Status: In Progress`
4. Implement - Follow SPEC.md references
5. Write tests - Must pass before marking complete
6. Commit - Reference task numbers in message

### Before Committing

```bash
cargo fmt
cargo clippy
cargo test
cargo build
```

### Commit Format

```
[Task-ID] Brief description
```

---

## Rust Notes

- **Toolchain**: `mise install rust`
- **Binary vs Lib**: In binary, use `crate::world::` not `crate::` for library types
- **Errors**: `anyhow` for fallible ops, `thiserror` for typed errors
- **Async**: `tokio` runtime
- **Web**: `axum` framework

---

## Dependencies

- `axum` - HTTP server
- `tokio` - Async runtime
- `serde`/`serde_json`/`serde_yaml` - Serialization
- `tar`/`flate2` - Tarball storage
- `chrono` - Timestamps
- `uuid` - World IDs
- `rand`/`rand_chacha` - RNG
- `anyhow`/`thiserror` - Error handling
