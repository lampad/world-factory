# World Factory

Procedural world and history generation system. Generate configurable earthlike planets with geological, climatic, and ecological systems; simulate pre-history; track historical events and notable figures; support configurable "being" species.

## Current Status

**Phase 1: Core World Generation - In Progress**

- **Build:** Compiles successfully
- **Tests:** 31/33 passing (2 Voronoi-related algorithmic failures)
- **Server:** Runs on port 8080
- **Storage:** Working tarball format (.wfw)
- **API:** Basic CRUD endpoints

### Known Issues

1. **Voronoi Algorithm** - `compute_voronoi_cell_edges()` in `src/world/generation/voronoi.rs` produces degenerate polygons (<3 vertices). Needs proper Fortune's algorithm or a crate like `vorocaine`.

2. **World Generation Not Wired** - `src/api/handlers.rs:54-61` has placeholder creation of empty mesh. Needs to invoke `GeographyGenerator`.

## Quick Start

```bash
# Install Rust (if not already)
mise install rust

# Build
cargo build

# Run tests
cargo test

# Start server
cargo run
```

Server runs at `http://localhost:8080`.

## Project Structure

- `SPEC.md` - Full technical specification
- `TASKS.md` - Task breakdown with owner/dependency tracking
- `src/` - Rust source code
  - `world/entities/` - Polygon, Biome, Resource, Planet types
  - `world/generation/` - Voronoi and Geography generation
  - `history/` - Beings, Societies, Events, Figures, Artifacts (stubs)
  - `persistence/` - Tarball storage
  - `api/` - HTTP handlers
- `web/` - HTML/Canvas visualization

## Documentation

See `SPEC.md` for architecture, algorithms, and API design.
See `TASKS.md` for task breakdown and current status.
