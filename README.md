# World Factory

Procedural world and history generation system. Generate configurable earthlike planets with geological, climatic, and ecological systems; simulate pre-history; track historical events and notable figures; support configurable "being" species with templated behaviors.

## Project Status

| Component | Status |
|-----------|--------|
| Build | ✅ Compiles successfully |
| Tests | ✅ 22/23 passing (1 ignored slow test) |
| World Generation | ✅ Complete (Voronoi, Geography, Climate, Resources, Wonders) |
| History Simulation | ✅ Complete (Species, Settlements, Events, Figures, Artifacts) |
| Persistence | ✅ Working (.wfw tarball format) |
| HTTP API | ✅ Complete (18 endpoints on port 3000) |
| Visualization | ✅ Working (Map, Timeline, Dashboard, Figures) |
| Factions | ❌ Not started (Phase 5 - deferred) |

### Working Features

- **World Generation**: Voronoi mesh with Lloyd relaxation, elevation, tectonics, erosion, rivers, climate zones, biome assignment, resource spawning, natural wonders
- **History**: Species templates with traits/behaviors, settlement spawning, population growth, society hierarchy (Family→Band→Tribe→Chiefdom→Nation), event generation, notable figures with biographies, historical artifacts
- **API**: Full CRUD for worlds, paginated history, map data, export
- **Visualization**: Canvas map with pan/zoom, biome colors, tooltips, history timeline with filtering, figures view

### Remaining Work

- Property-based/generative tests
- Political boundaries overlay on map
- Dashboard charts
- Phase 5: Faction turn resolution system

---

## Quick Start

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Or via mise
mise install rust

# Build
cargo build

# Test
cargo test

# Run server
cargo run
```

Server starts on **http://localhost:3000**. Open in browser for the visualization UI.

### Demo Workflow

```bash
# 1. Create a world
curl -X POST http://localhost:3000/api/v1/worlds \
  -H "Content-Type: application/json" \
  -d '{"name": "My World", "config": {"dimensions": {"width": 32, "height": 32}}}'

# 2. List worlds
curl http://localhost:3000/api/v1/worlds

# 3. Get map data
curl http://localhost:3000/api/v1/worlds/{uuid}/map | jq '.polygons | length'

# 4. Get history
curl "http://localhost:3000/api/v1/worlds/{uuid}/history/events?page_size=10"

# 5. Export
curl -O http://localhost:3000/api/v1/worlds/{uuid}/export
```

### Configuration

Default generates a 32x32 world with 100 years of pre-history:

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
│   │   ├── mod.rs           # World container
│   │   ├── entities/        # Data models
│   │   │   ├── polygon.rs   # Voronoi mesh, Point2D, BoundingBox
│   │   │   ├── planet.rs    # Planet, Geography, TectonicPlate
│   │   │   ├── biome.rs     # BiomeType (20+), Biome
│   │   │   ├── resource.rs  # ResourceType (20+), Resource
│   │   │   └── wonders.rs   # NaturalWonder types
│   │   └── generation/
│   │       ├── voronoi.rs   # Voronoi mesh generation
│   │       ├── geography.rs # Elevation, tectonics, rivers, climate
│   │       └── wonders.rs   # Natural wonders generation
│   ├── history/             # History simulation
│   │   ├── beings.rs        # SpeciesTemplate, traits, behaviors
│   │   ├── societies.rs     # Settlement, CivilizationEngine
│   │   ├── events.rs        # HistoricalEvent, EventType
│   │   ├── event_engine.rs  # Event probability calculation
│   │   ├── figures.rs       # HistoricalFigure, DeedType
│   │   ├── artifacts.rs     # Artifact, ArtifactType, effects
│   │   ├── factions.rs      # Faction system (Phase 5 stub)
│   │   ├── simulation.rs    # Year-by-year simulation
│   │   └── state.rs         # HistoryState container
│   ├── persistence/         # Storage layer
│   │   └── storage.rs       # .wfw tarball save/load
│   └── api/                 # HTTP handlers
│       ├── handlers.rs      # All endpoint handlers
│       └── routes.rs        # Route definitions
├── tests/
│   ├── world_generation_tests.rs   # 22 tests
│   ├── history_integration_tests.rs
│   └── save_load_tests.rs
└── web/
    ├── index.html           # SPA entry
    ├── css/styles.css       # Styling
    └── js/
        ├── app.js           # Main app, API integration
        ├── map-view.js      # Canvas rendering, pan/zoom
        ├── timeline.js      # History timeline with filters
        ├── dashboard.js     # World stats display
        └── figures.js       # Notable figures view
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
│      - Natural wonders (canyons, waterfalls, reefs, etc.)    │
├─────────────────────────────────────────────────────────────┤
│  History Simulation Engine                                    │
│  └── Species → Settlements → Events → Figures → Artifacts   │
│      - Configurable species with traits/behaviors            │
│      - Population growth model                               │
│      - Society hierarchy (Family→Nation)                      │
│      - Cataclysmic artifacts                                 │
├─────────────────────────────────────────────────────────────┤
│  Persistence (.wfw tarball)                                  │
│  └── gzip compressed JSON                                    │
├─────────────────────────────────────────────────────────────┤
│  Visualization (HTML/Canvas)                                  │
│  └── Map with pan/zoom, timeline, dashboard, figures         │
└─────────────────────────────────────────────────────────────┘
```

### Generation Pipeline

```
Quasirandom Points (R2 sequence)
        ↓
Delaunay Triangulation (delaunator crate)
        ↓
Voronoi Cells (circumcenters, clipped to bounds)
        ↓
Lloyd Relaxation (optional iterations)
        ↓
Elevation (graph-based distance from coast)
        ↓
Tectonic Plates (5-10 plates, boundary mountains)
        ↓
Erosion (fluvial + thermal, configurable iterations)
        ↓
Ocean Detection (flood-fill from edges)
        ↓
River Generation (gradient descent)
        ↓
Climate (temperature + precipitation)
        ↓
Biome Assignment (temperature × precipitation matrix)
        ↓
Resources (biome affinity + probability)
        ↓
Natural Wonders (unique geographic combinations)
        ↓
History Simulation (species → settlements → events → figures → artifacts)
```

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
| `rand` / `rand_chacha` | RNG (ChaCha8 deterministic) |
| `delaunator` | Delaunay triangulation |
| `ndarray` / `noise` | Math utilities |
| `anyhow` / `thiserror` | Error handling |
| `tracing` | Logging |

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

# Run clippy
cargo clippy

# Format
cargo fmt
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
| GET | `/api/v1/worlds/:id/history/events` | Get events (paginated) |
| GET | `/api/v1/worlds/:id/figures` | Get notable figures |
| GET | `/api/v1/worlds/:id/figures/:figure_id` | Get figure detail |
| GET | `/api/v1/worlds/:id/settlements` | Get settlements |
| GET | `/api/v1/worlds/:id/artifacts` | Get artifacts |
| GET | `/api/v1/worlds/:id/settlements/map` | Get settlements with territory |

### Export

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/v1/worlds/:id/export` | Download .wfw file |
| GET | `/api/v1/worlds/:id/export.json` | Export as JSON |

### Query Parameters

- `/history/events?page=1&page_size=50&event_type=battle`
- `/figures?notable_only=true&limit=20`

---

## For Contributing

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

### Finding Work

See **TASKS.md** for the task board with dependencies and priorities.

---

## License

MIT
