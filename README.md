# World Factory

Procedural world and history generation system. Generate configurable earthlike planets with geological, climatic, and ecological systems; simulate pre-history; track historical events and notable figures; support configurable "being" species with templated behaviors.

## Project Status

| Component | Status |
|-----------|--------|
| Build | ✅ Compiles successfully |
| Tests | ✅ 38/38 passing (1 ignored slow test) |
| World Generation | ✅ Complete (Voronoi, Geography, Climate, Resources) |
| History Simulation | ✅ Complete (Species, Settlements, Events, Figures, Artifacts) |
| Persistence | ✅ Working (.wfw tarball format) |
| HTTP API | ✅ Complete (18 endpoints on port 3000) |
| Visualization | ⚠️ Partial (Map, Timeline work; Factions pending) |
| Factions | ❌ Not started (Phase 5 - deferred) |

### Working Features

- **World Generation**: Voronoi mesh with Lloyd relaxation, elevation, tectonics, erosion, rivers, climate zones, biome assignment, resource spawning
- **History**: Species templates with traits/behaviors, settlement spawning, population growth, society hierarchy (Family→Band→Tribe→Chiefdom→Nation), event generation, notable figures with biographies, historical artifacts
- **API**: Full CRUD for worlds, paginated history, map data, export
- **Visualization**: Canvas map with pan/zoom, biome colors, tooltips, history timeline with filtering

### Missing Features

- Natural wonders generation (canyons, waterfalls, mountains, reefs)
- Property-based/generative tests
- Political boundaries overlay on map
- Detailed figure profiles
- Dashboard charts
- Active disaster display
- Phase 5: Faction turn resolution system

---

## Quick Start

```bash
# Install Rust via mise
mise install rust

# Build
cargo build

# Test (all 38 tests pass)
cargo test

# Run server
cargo run
```

Server starts on **http://localhost:3000**.

### Generate a World

```bash
curl -X POST http://localhost:3000/api/v1/worlds \
  -H "Content-Type: application/json" \
  -d '{"name": "My World", "config": {"dimensions": {"width": 32, "height": 32}}}'

# List all worlds
curl http://localhost:3000/api/v1/worlds

# Get world details
curl http://localhost:3000/api/v1/worlds/{uuid}

# Get map data (for visualization)
curl http://localhost:3000/api/v1/worlds/{uuid}/map

# Get history timeline
curl http://localhost:3000/api/v1/worlds/{uuid}/history/events

# Export as .wfw file
curl -O http://localhost:3000/api/v1/worlds/{uuid}/export

# Delete a world
curl -X DELETE http://localhost:3000/api/v1/worlds/{uuid}
```

### Configuration

Default configuration generates a 32x32 world with 100 years of pre-history:

```json
{
  "name": "My World",
  "config": {
    "dimensions": { "width": 32, "height": 32 },
    "time": { "pre_history_years": 100 },
    "geography": {
      "erosion_iterations": 100,
      "sea_level": 0.3
    },
    "resources": { "richness": "normal" }
  }
}
```

All config options:

| Field | Default | Description |
|-------|---------|-------------|
| `dimensions.width` | 32 | Width (1-64) |
| `dimensions.height` | 32 | Height (1-64) |
| `time.pre_history_years` | 100 | Years of history to simulate |
| `geography.erosion_iterations` | 100 | Erosion simulation depth |
| `geography.sea_level` | 0.3 | Ocean threshold (0.0-1.0) |
| `climate.disaster_frequency` | "medium" | low, medium, high |
| `resources.richness` | "normal" | poor, normal, rich, abundant |
| `seed` | random | For reproducible worlds |

---

## Project Structure

```
world-factory/
├── Cargo.toml
├── src/
│   ├── main.rs              # Server entry (Axum on port 3000)
│   ├── lib.rs               # Library re-exports
│   ├── config/              # Configuration types
│   │   └── world_config.rs  # WorldConfig with validation
│   ├── world/
│   │   ├── mod.rs           # World type
│   │   ├── entities/        # Data models
│   │   │   ├── polygon.rs   # Voronoi mesh, Point2D, BoundingBox
│   │   │   ├── planet.rs    # Planet, Geography, TectonicPlate
│   │   │   ├── biome.rs     # BiomeType (20+), Biome
│   │   │   └── resource.rs  # ResourceType (20+), Resource
│   │   └── generation/
│   │       ├── voronoi.rs   # Voronoi mesh generation
│   │       └── geography.rs  # Elevation, tectonics, rivers, climate
│   ├── history/             # History simulation
│   │   ├── beings.rs        # SpeciesTemplate, traits, behaviors
│   │   ├── societies.rs     # Settlement, CivilizationEngine
│   │   ├── events.rs       # HistoricalEvent, EventType
│   │   ├── event_engine.rs  # Event probability calculation
│   │   ├── figures.rs       # HistoricalFigure, DeedType
│   │   ├── artifacts.rs     # Artifact, ArtifactType, effects
│   │   ├── simulation.rs    # Year-by-year simulation
│   │   └── state.rs         # HistoryState container
│   ├── persistence/         # Storage layer
│   │   └── storage.rs       # .wfw tarball save/load
│   └── api/                 # HTTP handlers
│       ├── handlers.rs      # All endpoint handlers
│       └── routes.rs        # Route definitions
├── tests/
│   ├── world_generation_tests.rs   # 15 tests
│   ├── history_integration_tests.rs # 12 tests
│   └── save_load_tests.rs         # 10 tests
└── web/
    ├── index.html           # SPA entry
    ├── css/styles.css       # Styling
    └── js/
        ├── app.js           # API integration
        ├── map-view.js      # Canvas rendering
        ├── timeline.js       # History timeline
        └── dashboard.js      # World stats
```

---

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     World Factory                             │
├─────────────────────────────────────────────────────────────┤
│  HTTP API (Axum, port 3000)                                 │
│  └── 18 endpoints: worlds CRUD, history, map, export         │
├─────────────────────────────────────────────────────────────┤
│  World Generation Engine                                      │
│  └── Voronoi → Geography → Climate → Biomes → Resources      │
│      - 20+ BiomeType variants                                │
│      - 20+ ResourceType variants                             │
│      - Tectonic plates, rivers, elevation                    │
├─────────────────────────────────────────────────────────────┤
│  History Simulation Engine                                    │
│  └── Species → Settlements → Events → Figures → Artifacts   │
│      - Configurable species with traits/behaviors            │
│      - Population growth model                               │
│      - Society hierarchy (Family→Nation)                     │
│      - Cataclysmic artifacts                                 │
├─────────────────────────────────────────────────────────────┤
│  Persistence (.wfw tarball)                                  │
│  └── gzip compressed JSON                                    │
├─────────────────────────────────────────────────────────────┤
│  Visualization (HTML/Canvas)                                 │
│  └── Map with pan/zoom, timeline, dashboard                  │
└─────────────────────────────────────────────────────────────┘
```

---

## For Contributing Agents

### Finding Work

1. Read **GOAL.md Section 9** - Unimplemented features and task board
2. Check dependencies in task descriptions
3. Implement feature following existing patterns
4. Write tests (must pass)
5. Update documentation if needed

### Before Committing

```bash
cargo fmt
cargo clippy
cargo test
cargo build
```

### Commit Format

```
feat: Add natural wonders generation
fix: Correct elevation constraint in erosion
test: Add property-based tests for Voronoi
docs: Update API documentation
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

| Package | Purpose |
|---------|---------|
| `axum` | HTTP server |
| `tokio` | Async runtime |
| `serde` / `serde_json` / `serde_yaml` | Serialization |
| `tar` / `flate2` | Tarball storage (gzip) |
| `chrono` | Timestamps |
| `uuid` | World IDs |
| `rand` / `rand_chacha` | RNG (deterministic) |
| `delaunator` | Delaunay triangulation |
| `anyhow` / `thiserror` | Error handling |

---

## Testing

```bash
# Run all tests
cargo test

# Run specific test suites
cargo test --test world_generation_tests
cargo test --test history_integration_tests
cargo test --test save_load_tests

# Run slow tests (64x64 performance)
cargo test -- --ignored

# Run with output
cargo test -- --nocapture

# Run clippy for warnings
cargo clippy
```

---

## API Reference

### World Management

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/v1/worlds` | Create new world |
| GET | `/api/v1/worlds` | List all worlds |
| GET | `/api/v1/worlds/:id` | Get world metadata |
| DELETE | `/api/v1/worlds/:id` | Delete world |

### World Data

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/worlds/:id/planet` | Get full planet data |
| GET | `/api/v1/worlds/:id/map` | Get render-ready map data |
| GET | `/api/v1/worlds/:id/history` | Get history summary |

### History

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/worlds/:id/history/events` | Get events (paginated) |
| GET | `/api/v1/worlds/:id/figures` | Get notable figures |
| GET | `/api/v1/worlds/:id/settlements` | Get settlements |
| GET | `/api/v1/worlds/:id/artifacts` | Get artifacts |

### Export

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/worlds/:id/export` | Download .wfw file |
| GET | `/api/v1/worlds/:id/export.json` | Export as JSON |

### Query Parameters for `/history/events`

- `page` - Page number (default: 1)
- `page_size` - Items per page (default: 50)
- `event_type` - Filter by event type (e.g., `settlement_founded`, `battle`)

---

## Known Issues & Future Work

See **GOAL.md Section 9** for detailed task board.

### High Priority
- [ ] Natural wonders generation
- [ ] Property-based tests

### Medium Priority
- [ ] Political boundaries overlay on map
- [ ] Detailed figure profiles in UI
- [ ] Dashboard charts
- [ ] Active disaster display

### Future (Phase 5)
- [ ] Faction turn resolution system (SWN-inspired)

---

## License

MIT
