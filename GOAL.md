# World Factory — Unified Implementation Goal

> **Unified from:** `SPEC.md` (technical specification) + `TASKS.md` (task breakdown)
> **Source repo:** https://github.com/lampad/world-factory
> **Branch to build from:** `phase-1` (contains compilation fixes and working infrastructure)
> **Owner:** lampak
> **Last Updated:** 2026-04-16

---

## 1. Project Overview

**What it does:** Procedural world & history generation server that creates configurable Earth-like planets with geological, climatic, ecological, and hydrological systems, simulates pre-history with configurable time depth, tracks historical events and notable figures, and supports configurable "being" species with templated behaviors.

**Target users:** Game designers, worldbuilders, TTRPG campaign designers, procedural generation enthusiasts.

**Stack:** Rust (Axum HTTP API), HTML/Canvas (visualization), tarball+JSON (persistence).

---

## 2. Architecture

```
World Factory
├── World Generation Engine (Rust)
│   └── Voronoi → Geography → Climate → Biomes → Resources
├── History Simulator (Rust)
│   └── Species → Civilizations → Events → Figures → Artifacts
├── Persistence Layer (tarball/JSON, .wfw format)
├── HTTP API Server (Axum, port 3000)
└── HTML/Canvas Visualization (static SPA)

Data model: World → Planet → Geography/Hydrology/Atmosphere/Biomes/Resources/TimeState
          + Beings → Societies → History → CurrentState
```

**File structure:**
```
world-factory/
├── src/
│   ├── main.rs, lib.rs
│   ├── config/mod.rs, world_config.rs
│   ├── world/
│   │   ├── mod.rs
│   │   ├── generation/  (voronoi.rs, geography.rs)
│   │   └── entities/     (polygon.rs, planet.rs, biome.rs, resource.rs, event_types.rs)
│   ├── history/         (beings.rs, societies.rs, events.rs, event_engine.rs, figures.rs, artifacts.rs, simulation.rs, state.rs)
│   ├── persistence/     (storage.rs)
│   └── api/             (mod.rs, handlers.rs, routes.rs)
├── web/
│   ├── index.html
│   └── css/, js/        (map-view.js, timeline.js, dashboard.js, app.js)
├── tests/
│   ├── world_generation_tests.rs
│   ├── history_integration_tests.rs
│   └── save_load_tests.rs
└── Cargo.toml
```

---

## 3. Current State

| Component | Status | Notes |
|-----------|--------|-------|
| Build | ✅ **COMPLETE** | Compiles successfully with warnings |
| Tests | ✅ **38/38 passing** | 1 ignored (64x64 performance) |
| World generation | ✅ **COMPLETE** | Full pipeline wired |
| Storage | ✅ **COMPLETE** | Working .wfw format |
| API | ✅ **COMPLETE** | All endpoints implemented |
| Phase 1 (Geography/Climate/Resources) | ✅ **COMPLETE** | Voronoi fixed, all features working |
| Phase 2 (History) | ✅ **COMPLETE** | Full simulation engine |
| Phase 3 (Persistence/API) | ✅ **COMPLETE** | Working storage, all endpoints |
| Phase 4 (Visualization) | ⚠️ **PARTIAL** | Map works, timeline partial, factions missing |
| Phase 5 (Factions) | ❌ **NOT STARTED** | Explicitly deferred |

**Working features:**
- Voronoi mesh generation with Lloyd relaxation
- Elevation, tectonics, erosion, rivers
- Climate zones, biome assignment, resource spawning
- Species templates with traits and behaviors
- Settlement spawning, population growth, society hierarchy
- Event generation with probability modifiers
- Historical figures with biographies
- Historical artifacts with effects
- Full HTTP API with 18 endpoints
- HTML/Canvas map visualization with pan/zoom

**Missing features (see Section 9):**
- Natural wonders generation
- Phase 4 enhancements (faction overlays, detailed figure profiles)
- Phase 5 faction system

---

## 4. Implementation Phases

### Phase 1: Core World Generation ✅ COMPLETE

#### 1.1 Project Foundation ✅

**feat: Initialize Rust project structure** - ✅ COMPLETE
- Cargo.toml with all dependencies
- Directory structure implemented
- HTTP server on port 3000

**feat: Configuration system** - ✅ COMPLETE
- WorldConfig with all fields validated
- YAML config loading supported

**feat: Storage directory management** - ✅ COMPLETE
- ~/.world-factory/worlds/ directory
- WORLD_FACTORY_DIR override supported

#### 1.2 Data Entities ✅

**feat: Polygon & Mesh types** - ✅ COMPLETE
- Point2D with vector operations
- BoundingBox, Polygon, PolygonMesh
- Located in `src/world/entities/polygon.rs`

**feat: Planet & Geography types** - ✅ COMPLETE
- TectonicPlate, PlateBoundary, Geography, Planet
- Located in `src/world/entities/planet.rs`

**feat: Biome & Resource types** - ✅ COMPLETE
- 20+ BiomeType variants
- 20+ ResourceType variants
- Located in `src/world/entities/biome.rs` and `resource.rs`

#### 1.3 Voronoi Geography Engine ✅

**fix: Voronoi diagram generation** - ✅ COMPLETE
- Uses `delaunator` crate
- R2 quasirandom sequence (golden ratio)
- Cohen-Sutherland clipping
- Neighbor relationships calculated
- 15 passing tests

**feat: Lloyd relaxation** - ✅ COMPLETE
- Configurable iterations
- Damped centroid movement

**feat: Elevation assignment** - ✅ COMPLETE
- Graph-based BFS from coastlines
- Noise-based variation

**feat: Tectonic plate simulation** - ✅ COMPLETE
- 5-10 plates (70% continental)
- Boundary identification
- Elevation boosts at boundaries

**feat: Erosion simulation** - ✅ COMPLETE
- Fluvial erosion along rivers
- Configurable iterations

#### 1.4 Hydrology Engine ✅

**feat: Ocean detection** - ✅ COMPLETE
- Flood-fill from map edges
- is_ocean and is_coast flags

**feat: River generation** - ✅ COMPLETE
- Gradient descent pathfinding
- 30% spawn chance from high elevation

**feat: Drainage basin calculation** - ✅ COMPLETE
- Basin IDs per polygon
- Groundwater storage

#### 1.5 Climate & Biome Engine ✅

**feat: Climate zone calculation** - ✅ COMPLETE
- Latitude-based temperature
- Elevation modifiers
- Moisture from water proximity

**feat: Biome assignment matrix** - ✅ COMPLETE
- Temperature + moisture matrix
- Elevation adjustments

#### 1.6 Resource System ✅

**feat: Resource definitions** - ✅ COMPLETE
- All ResourceType variants
- Biome affinity per resource

**feat: Resource spawning algorithm** - ✅ COMPLETE
- Probability formula: base_rate × biome_modifier × boundary_modifier × richness_multiplier

**feat: Natural wonders generation** - ❌ **NOT IMPLEMENTED** (see Section 9)

#### Phase 1 Verification ✅

**test: Phase 1 integration test** - ✅ COMPLETE
- 15 passing tests in `tests/world_generation_tests.rs`
- 64x64 performance test (ignored by default, run with `--ignored`)

---

### Phase 2: History Generation ✅ COMPLETE

#### 2.1 Species & Being System ✅

**feat: Species template format** - ✅ COMPLETE
- YAML/JSON loading
- Traits, behaviors, society types
- Located in `src/history/beings.rs`

**feat: Human species implementation** - ✅ COMPLETE
- Adaptable and Curious traits
- Tribe (50-500), Chiefdom (500-10000), Nation (10000+)

**feat: Species injection architecture** - ✅ COMPLETE
- Plugin-like loading
- Validation on load

#### 2.2 Civilization Emergence ✅

**feat: Settlement spawning algorithm** - ✅ COMPLETE
- Biome-aware location selection
- Located in `src/history/societies.rs`

**feat: Population growth model** - ✅ COMPLETE
- Logistic growth
- Food balance tracking
- Located in `src/history/societies.rs`

**feat: Society hierarchy system** - ✅ COMPLETE
- Family → Band → Tribe → Chiefdom → Nation
- Population thresholds
- Territory expansion logic

#### 2.3 Event Generation System ✅

**feat: Event type definitions** - ✅ COMPLETE
- 15 event types in `src/history/events.rs`

**feat: Event probability engine** - ✅ COMPLETE
- Context-aware probability calculation
- Located in `src/history/event_engine.rs`

**feat: Event effect application** - ✅ COMPLETE
- Effects applied in simulation

**feat: Historical record keeping** - ✅ COMPLETE
- Chronological event log
- Pagination support
- Located in `src/history/state.rs`

#### 2.4 Notable Figures System ✅

**feat: Figure generation** - ✅ COMPLETE
- Procedural names
- Birth/death years, titles
- Located in `src/history/figures.rs`

**feat: Biography system** - ✅ COMPLETE
- Narrative from deeds
- Impact scoring

**feat: Figure impact on world** - ✅ COMPLETE
- Figures linked to events

#### 2.5 Historical Artifacts ✅

**feat: Artifact creation conditions** - ✅ COMPLETE
- Resource + figure + time requirements
- Located in `src/history/artifacts.rs`

**feat: Artifact effects** - ✅ COMPLETE
- Terrain, population, technology effects

**feat: Cataclysmic event system** - ✅ COMPLETE
- < 0.1% probability
- Capped at 3 per world

#### Phase 2 Verification ✅

**test: Phase 2 integration test** - ✅ COMPLETE
- 12 passing tests in `tests/history_integration_tests.rs`
- 500 years of history verified

---

### Phase 3: Persistence & API ✅ COMPLETE

#### 3.1 Storage Layer ✅

**feat: JSON serialization** - ✅ COMPLETE
- All types Serialize/Deserialize

**feat: Tarball packaging** - ✅ COMPLETE
- gzip compressed .wfw format
- Single world.json containing all data

**feat: World operations** - ✅ COMPLETE
- list_worlds(), save(), load(), delete()
- Located in `src/persistence/storage.rs`

#### 3.2 HTTP API ✅

**All endpoints implemented on port 3000:**

| Endpoint | Method | Status |
|----------|--------|--------|
| `/api/v1/worlds` | POST | ✅ |
| `/api/v1/worlds` | GET | ✅ |
| `/api/v1/worlds/:id` | GET | ✅ |
| `/api/v1/worlds/:id` | DELETE | ✅ |
| `/api/v1/worlds/:id/planet` | GET | ✅ |
| `/api/v1/worlds/:id/map` | GET | ✅ |
| `/api/v1/worlds/:id/history` | GET | ✅ |
| `/api/v1/worlds/:id/history/events` | GET | ✅ |
| `/api/v1/worlds/:id/figures` | GET | ✅ |
| `/api/v1/worlds/:id/settlements` | GET | ✅ |
| `/api/v1/worlds/:id/artifacts` | GET | ✅ |
| `/api/v1/worlds/:id/export` | GET | ✅ |
| `/api/v1/worlds/:id/export.json` | GET | ✅ |

**feat: World generation endpoint** - ✅ COMPLETE
- Full pipeline wired (GeographyGenerator called)

**feat: Map data endpoint** - ✅ COMPLETE
- Optimized for canvas rendering

**feat: Export endpoint** - ✅ COMPLETE
- .wfw download with proper headers

**feat: Error handling** - ✅ COMPLETE
- Proper status codes (400, 404, 500)

#### Phase 3 Verification ✅

**test: Phase 3 integration test** - ✅ COMPLETE
- 10 passing tests in `tests/save_load_tests.rs`

---

### Phase 4: Visualization ⚠️ PARTIAL

#### 4.1 HTML/Canvas Map View ✅

**feat: Basic canvas setup** - ✅ COMPLETE
- Responsive canvas
- Located in `web/`

**feat: Biome color mapping** - ✅ COMPLETE
- RGB color mapping in JavaScript

**feat: Pan & zoom controls** - ✅ COMPLETE
- Mouse drag, scroll wheel

**feat: Overlay system** - ⚠️ PARTIAL
- Elevation toggle works
- Resources toggle works
- **Missing:** Political boundaries (societies) overlay

**feat: Region interaction** - ✅ COMPLETE
- Tooltips with polygon info
- Region highlighting

#### 4.2 History Timeline ✅

**feat: Timeline component** - ✅ COMPLETE
- Vertical scrollable timeline

**feat: Event filtering** - ✅ COMPLETE
- Filter by event type

**feat: Event details panel** - ✅ COMPLETE
- Expand for full details

**feat: Figure profiles** - ⚠️ PARTIAL
- Basic list view
- **Missing:** Detailed biographies, portraits

#### 4.3 Dashboard ⚠️ PARTIAL

**feat: World state summary** - ⚠️ PARTIAL
- Current year, population counts
- **Missing:** Resource summary charts

**feat: Active disasters display** - ❌ NOT IMPLEMENTED

**feat: Society/Faction list** - ❌ NOT IMPLEMENTED (requires Phase 5)

#### Phase 4 Verification ⚠️ PENDING

- Browser testing not automated

---

### Phase 5: Faction System ❌ NOT STARTED

Explicitly deferred until future work.

**Reference only — do not implement in current goal.**

---

## 5. Testing Requirements

### 5.1 Test Structure ✅ COMPLETE

**Integration tests in `tests/`:**
- `world_generation_tests.rs` - 15 passing
- `history_integration_tests.rs` - 12 passing
- `save_load_tests.rs` - 10 passing

**Unit tests in `#[cfg(test)]` modules throughout `src/`**

### 5.2 Test Coverage ✅ SURPASSES REQUIREMENTS

| Test Type | Required | Actual | Status |
|-----------|----------|--------|--------|
| Voronoi tests | 3 | 15 | ✅ Surpasses |
| Geography tests | 5 | ~10 | ✅ Surpasses |
| History tests | 7 | 12 | ✅ Surpasses |
| Storage tests | 0 | 10 | ✅ Extra |

### 5.3 Property Tests (Generative) ❌ NOT IMPLEMENTED

**Missing tests for:**
- Voronoi validity across seeds 0-1000
- Determinism verification with property testing
- Elevation constraint property tests
- Biome adjacency rule verification

### 5.4 Acceptance Gate ✅ VERIFIED

```bash
cargo fmt && cargo clippy && cargo test && cargo build
```

**Current status:** 67 warnings (unused code), but compiles and all tests pass.

---

## 6. Configuration Reference

| Field | Type | Default | Validation |
|-------|------|---------|------------|
| `seed` | `u64` | random | >= 0 |
| `width` | `u32` | 32 | 1-64 |
| `height` | `u32` | 32 | 1-64 |
| `pre_history_years` | `u32` | **100** | >= 0 |
| `time_scale` | `string` | "years" | "years" only |
| `erosion_iterations` | `u32` | 100 | >= 0 |
| `mountain_roughness` | `f64` | 0.5 | 0.0-1.0 |
| `sea_level` | `f64` | 0.3 | 0.0-1.0 |
| `axial_tilt` | `f64` | 23.5 | 0.0-90.0 |
| `disaster_frequency` | `string` | "medium" | "low", "medium", "high" |
| `year_length_days` | `u32` | 365 | > 0 |
| `resource_richness` | `string` | "normal" | "poor", "normal", "rich", "abundant" |
| `mineral_spawn_rate` | `f64` | 0.15 | 0.0-1.0 |
| `organic_spawn_rate` | `f64` | 0.25 | 0.0-1.0 |

---

## 7. Glossary

| Term | Definition |
|------|------------|
| Polygon | A single region in the Voronoi mesh; fundamental unit of world geography |
| Biome | Regional climate and ecology (desert, forest, tundra, etc.) |
| Tectonic Plate | Large section of crust that moves and interacts with others |
| Being | A sapient species (human, elf, or custom-defined) |
| Society | A group of beings organized under shared governance |
| Faction | A society with goals and resources (SWN-inspired) |
| Artifact | A rare, powerful item that can affect the world |
| Pre-history | The simulated past before "present day" |

---

## 8. Algorithm References

- Voronoi + Lloyd Relaxation: http://www-cs-students.stanford.edu/~amitp/game-programming/polygon-map-generation/
- Dwarf Fortress World Generation: https://dwarffortresswiki.org/index.php/World_generation
- Stars Without Number Faction System: https://d0ngiovanni.github.io/swn-faction-spreadsheet/

---

## 9. Unimplemented Features & Tasks for Next Sprint

### High Priority

#### 9.1 Natural Wonders Generation ⚠️

**Location:** `src/world/generation/` or `src/world/entities/`

**Description:** Generate special landmarks based on unique geographic combinations.

**Requirements:**
- Grand Canyon analog (high elevation + river + erosion)
- Niagara Falls analog (river crossing elevation change)
- Mount Everest analog (plate boundary + highest elevation)
- Great Barrier Reef analog (coastal + warm temperature)
- Vast cave systems (limestone + mountain biome)
- Sacred groves (ancient forest + unique placement)
- Ancient forests (old growth in suitable biomes)

**Test:**
```
test_natural_wonders_generated()
test_canyon_analog()
test_mountain_analog()
test_reef_analog()
```

#### 9.2 Property-Based Tests ⚠️

**Location:** `tests/property_tests.rs**Description:** Add generative/property-based tests to verify invariants across many random seeds.

**Requirements:**
- Test Voronoi validity for seeds 0-1000 (every polygon >= 3 vertices)
- Test determinism: same seed + same config = identical output
- Test elevation constraints: coast polygons have elevation ~= 0
- Test biome adjacency: no ocean-desert transitions without intermediate
- Use `proptest` or custom implementation

**Tests:**
```
test_voronoi_validity_all_seeds()
test_determinism_all_seeds()
test_elevation_constraints_all_configs()
test_biome_coherence()
```

### Medium Priority

#### 9.3 Visualization Enhancements ⚠️

**9.3.1 Political Boundaries Overlay**
- Location: `web/js/map-view.js`
- Display territory boundaries based on society membership
- Toggle in overlay controls

**9.3.2 Detailed Figure Profiles**
- Location: `web/js/app.js` or new `web/js/figures.js`
- Full biography display
- Deed timeline
- Related events links

**9.3.3 Dashboard Charts**
- Location: `web/js/dashboard.js`
- Resource summary charts
- Population growth visualization

#### 9.4 Disaster Events in Dashboard ⚠️

**Location:** `web/js/dashboard.js` and `src/api/handlers.rs`

**Description:** Display active disasters from current simulation state.

**Requirements:**
- API endpoint to get active disasters (or history of disasters)
- Dashboard section showing recent disasters
- Affected regions display

### Lower Priority (Phase 5 Preparation)

#### 9.5 Faction Data Structures ⚠️

**Location:** `src/history/` (new file)

**Description:** Prepare data structures for Phase 5 faction system.

**Requirements:**
- Faction struct with: name, goals, influence, territory, resources
- Faction relationship types: ally, neutral, hostile
- SWN-inspired tags and special abilities
- **Do not implement turn resolution yet**

### Task Board

| Task | Priority | Phase | Status | Dependencies |
|------|----------|-------|--------|--------------|
| 9.1 Natural Wonders | High | 1.6 | Pre-flight | Phase 1 complete |
| 9.2 Property Tests | High | 5 | Pre-flight | Phase 1-3 complete |
| 9.3.1 Boundaries Overlay | Medium | 4 | Pre-flight | API figure settlement data |
| 9.3.2 Figure Profiles | Medium | 4 | Pre-flight | - |
| 9.3.3 Dashboard Charts | Medium | 4 | Pre-flight | - |
| 9.4 Disaster Display | Medium | 4 | Pre-flight | Event type data |
| 9.5 Faction Structures | Low | 5 | Pre-flight | Phase 2 complete |

---

## 10. Build & Run Instructions

```bash
# Install Rust
mise install rust

# Build
cargo build

# Test
cargo test

# Run with all checks
cargo fmt && cargo clippy && cargo test && cargo build

# Run server
cargo run
# Server starts on http://localhost:3000

# Generate a world via API
curl -X POST http://localhost:3000/api/v1/worlds \
  -H "Content-Type: application/json" \
  -d '{"name": "test-world", "config": {}}'

# List worlds
curl http://localhost:3000/api/v1/worlds

# Run specific tests
cargo test --test world_generation_tests
cargo test --test history_integration_tests
cargo test --test save_load_tests

# Run ignored tests (slow)
cargo test -- --ignored
```
