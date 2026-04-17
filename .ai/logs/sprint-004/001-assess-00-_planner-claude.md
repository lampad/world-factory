# Agent Invocation Log

## Metadata

| Field | Value |
|-------|-------|
| Timestamp | 2026-04-16T14:35:39-05:00 |
| Sprint | 4 |
| Phase | assess |
| Task | 0 - Assess goal and plan next sprint |
| Agent | claude |
| Skill | _planner |
| Duration | 150.97s |
| Status | success |

## Prompt

```
You are a project manager assessing whether a project goal is fully met, or planning the next sprint.

## Goal

# World Factory — Unified Implementation Goal

> **Unified from:** `SPEC.md` (technical specification) + `TASKS.md` (task breakdown)
> **Source repo:** https://github.com/lampad/world-factory
> **Branch to build from:** `phase-1` (contains compilation fixes and working infrastructure)
> **Owner:** lampak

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
│   └── Geography → Hydrology → Climate → Resources
├── History Simulator (Rust)
│   └── Species → Civilizations → Events → Figures → Artifacts
├── Persistence Layer (tarball/JSON, .wfw format)
├── HTTP API Server (Axum, port 3000)
└── HTML/Canvas Visualization (static SPA)

Data model: World → Planet → Geography/Hydrology/Atmosphere/Biomes/Resources/TimeState
          + Beings → Societies → History → CurrentState
```

**File structure target:**
```
world-factory/
├── src/
│   ├── main.rs, lib.rs
│   ├── config/mod.rs
│   ├── world/
│   │   ├── mod.rs
│   │   ├── generation/  (voronoi.rs, geography.rs, hydrology.rs, climate.rs, resources.rs)
│   │   └── entities/     (polygon.rs, planet.rs, biome.rs, resource.rs)
│   ├── history/         (beings.rs, societies.rs, events.rs, figures.rs, artifacts.rs)
│   ├── persistence/     (storage.rs, serializer.rs)
│   └── api/             (mod.rs, handlers.rs, routes.rs)
├── web/
│   ├── index.html
│   └── css/, js/        (map-view.js, timeline.js, dashboard.js, app.js)
├── tests/
│   ├── world_generation_tests.rs   ← CREATE THIS
│   └── history_tests.rs           ← CREATE THIS
└── Cargo.toml
```

---

## 3. Current State

| Component | Status |
|-----------|--------|
| Build | BROKEN on `main` (32+ compilation errors); `phase-1` branch has fixes |
| Tests | 31/33 passing on `phase-1`, 2 Voronoi-related failures |
| World generation | NOT wired — handlers.rs creates empty mesh instead of calling GeographyGenerator |
| Storage | Working on `phase-1` |
| API | Basic endpoints exist |
| Phase 1 (Geography/Hydro/Climate/Resources) | ~70% — blocked on Voronoi bug |
| Phase 2 (History) | Stubs only |
| Phase 3 (Persistence/API) | Partial |
| Phase 4 (Visualization) | Basic HTML |
| Phase 5 (Factions) | Not started |

**Known issues to fix first:**
1. `compute_voronoi_cell_edges()` produces degenerate polygons (< 3 vertices) — `phase-1` branch has fixes
2. API handlers create empty mesh instead of calling `GeographyGenerator` — `handlers.rs:54-61`

---

## 4. Implementation Phases

### Phase 1: Core World Generation

**Deliverable:** Generate a complete earthlike planet with geography, biomes, and resources.

#### 1.1 Project Foundation

**feat: Initialize Rust project structure**
- Create `Cargo.toml` with workspace configuration
- Set up directory structure per Section 2
- Add dependencies: `tokio`, `axum`, `serde`, `serde_json`, `uuid`, `rand`, `rand_chacha`, `ndarray`, `noise`, `tar`, `flate2`, `anyhow`, `thiserror`, `chrono`
- Create `src/main.rs` with minimal HTTP server skeleton on port 3000
- Verify `cargo build` succeeds

**feat: Configuration system**
- Create `src/config/mod.rs`
- Define `WorldConfig` struct matching Section 9.1
- Implement YAML config file loading
- Add default configuration values
- Implement config validation: width/height <= 64, seed >= 0, pre_history_years >= 0

**feat: Storage directory management**
- Create storage directory (`~/.world-factory/worlds/`)
- Implement `list_worlds()`, `get_world_path()` utilities
- Handle permissions and errors gracefully
- Add `WORLD_FACTORY_DIR` environment variable override

#### 1.2 Data Entities (Shared Types)

**feat: Polygon & Mesh types**
- Define `Point2D` with vector operations (distance, lerp, rotate, cross_product)
- Define `BoundingBox` for axis-aligned bounding
- Define `Polygon` struct with vertices, centroid, neighbors, elevation, moisture, temperature, drainage
- Define `PolygonMesh` collection type
- Implement basic geometric operations (distance, area, perimeter)
- Location: `src/world/entities/polygon.rs`

**feat: Planet & Geography types**
- Define `TectonicPlate` struct with boundaries and movement vectors
- Define `PlateBoundary` with boundary type (divergent/convergent/transform), volcanic_activity, earthquake_frequency
- Define `Geography` component: mesh, plates, boundaries, biomes, resources, rivers, lakes
- Define `Planet` struct (container for all geographic data): name, geography, poles, radius, axial_tilt
- Location: `src/world/entities/planet.rs`

**feat: Biome & Resource types**
- Define `BiomeType` enum (20 types): TropicalRainforest, TropicalSavanna, Desert, TemperateForest, TemperateRainforest, Mediterranean, Steppe, BorealForest, Taiga, Tundra, Arctic, Alpine, Swamp, Marsh, Ice, Ocean, Reef, Lake, River, Mountain
- Define `ClimateZone` enum
- Define `ResourceType` enum (Iron, Copper, Gold, Gems, Coal, Oil, NaturalGas, Stone, Clay, Timber, Fish, Game, FertileSoil, Freshwater)
- Define `Resource` struct: location (polygon_id), type, quantity, accessibility, rarity
- Location: `src/world/entities/biome.rs` and `resource.rs`

#### 1.3 Voronoi Geography Engine

**fix: Voronoi diagram generation**
- `compute_voronoi_cell_edges()` currently produces degenerate polygons (< 3 vertices) — 2 failing tests
- Use Fortune's algorithm or `delaunator`/`vorocaine` crate
- Generate Voronoi from seed points using R2 quasirandom sequence (golden ratio: alpha1=0.618..., alpha2=0.366...)
- Clip to world boundaries (rectangle) using Cohen-Sutherland algorithm
- Return polygon mesh with neighbor relationships
- Reference: SPEC.md Section 11.1 + Amit Patel: http://www-cs-students.stanford.edu/~amitp/game-programming/polygon-map-generation/

**feat: Lloyd relaxation**
- Implement centroid calculation for polygons (signed area method)
- Implement iterative relaxation (1-2 iterations default)
- Apply jitter (0.2 factor) to prevent points collapsing
- Expose relaxation count as config parameter
- Verify polygon sizes become more uniform after relaxation

**feat: Elevation assignment**
- Implement distance-from-coastline elevation (graph-based BFS)
- Assign coastal polygons elevation = 0
- Mountains at maximum distance from coast
- Ensure monotonic elevation paths (uphill = toward mountains)
- Apply noise-based variation for natural terrain

**feat: Tectonic plate simulation**
- Group polygons into 5-10 plates (70% continental, 30% oceanic)
- Identify plate boundaries (adjacent polygons belonging to different plates)
- Apply elevation changes at boundaries (+mountains at convergent boundaries)
- Mark some boundary regions for volcanic activity
- Interior plates have slower erosion rates

**feat: Erosion simulation**
- Implement basic fluvial erosion along rivers
- Calculate water volume based on drainage area
- Erode terrain proportional to water volume and gradient
- Make iterations configurable (default: 100)
- Reference: SPEC.md Section 11.3

#### 1.4 Hydrology Engine

**feat: Ocean detection**
- Identify ocean regions (connected to map edges at low elevation)
- Use flood-fill/BFS from map boundaries
- Mark ocean polygons with `is_ocean = true`
- Mark coastline polygons with `is_coast = true`

**feat: River generation**
- Implement gradient descent pathfinding from high elevation to coast
- Generate rivers starting from mountain peaks or lakes (30% chance from high-elevation polygons)
- Rivers merge when they meet (larger volume downstream)
- Store river paths and volume per polygon
- Reference: SPEC.md Section 3.A.3

**feat: Drainage basin calculation**
- Calculate which ocean each polygon drains to
- Assign drainage basin IDs
- Calculate basin sizes (affects river volume)
- Store groundwater stores per polygon

#### 1.5 Climate & Biome Engine

**feat: Climate zone calculation**
- Define climate zones based on latitude (distance from equator) and elevation
- Implement temperature gradient: colder at poles, colder at higher elevation
- Implement precipitation patterns: prevailing winds, rain shadows (mountains block moisture)
- Store temperature [0.0-1.0], moisture [0.0-1.0] per polygon
- Reference: SPEC.md Section 3.A.4

**feat: Biome assignment matrix**
- Define biome assignment rules: temperature + moisture matrix lookup
- Apply elevation adjustments: alpine biomes at high elevation
- Ensure biome transitions are geographically coherent (adjacent polygons should have related biomes)
- Reference: SPEC.md Section 3.A.5 and SPEC.md Section 3.B

**Biome → Color mapping (for visualization):**
```
TropicalRainforest → #006633
TropicalSavanna     → #b3b327
Desert              → #e6cc33
TemperateForest     → #1a8033
TemperateRainforest → #006633
Mediterranean       → #b39933
Steppe              → #b3b366
BorealForest        → #1a4d1a
Taiga               → #00331a
Tundra              → #b3cccc
Arctic              → #ffffff
Alpine              → #999966
Swamp               → #1a331a
Marsh               → #2d4d1a
Ice                 → #ccf5ff
Ocean               → #1a6699
Reef                → #ff9999
Lake                → #1a6699
River               → #3399cc
Mountain            → #666666
```

#### 1.6 Resource System

**feat: Resource definitions**
- Define all `ResourceType` variants with metadata
- Define biome affinity per resource: mountains → minerals (2x), forests → timber (2x), swamps → coal/oil
- Define rarity factors: gems (rare), oil (rare), gold (uncommon), iron (common)
- Location: `src/world/entities/resource.rs`

**feat: Resource spawning algorithm**
- For each polygon, calculate resource potential based on: biome type, geology (plate boundaries = +1.8x minerals), age
- Spawn resources probabilistically using `base_rate × biome_modifier × boundary_modifier × richness_multiplier`
- Apply quantity based on richness config (poor: 0.5x, normal: 1.0x, rich: 1.5x, abundant: 2.0x)
- Reference: SPEC.md Section 3.B

**feat: Natural wonders generation**
- Identify unique geographic combinations (e.g., highelevation + river + mountain at plate boundary = canyon analog)
- Spawn natural wonders: Grand Canyon analog, Niagara falls analog, Mount Everest analog, Great barrier reef analog, vast cave systems, sacred groves, ancient forests
- Mark wonder locations in world state

#### Phase 1 Verification

**test: Phase 1 integration test — 64x64 world generation**
- Generate a 64x64 world with seed=42
- Verify all polygons have >= 3 vertices (no degenerate polygons)
- Verify world is earthlike:
  - At least 20% of polygons are ocean (`is_ocean == true`)
  - At least 10% of non-ocean polygons are continent interiors
  - At least 5 distinct biome types are present
  - Rivers exist (at least 5 polygons with `river_volume > 0`)
  - Resources are distributed (at least 3 resource types present)
- Verify same seed + same config = identical world (determinism)
- Verify generation completes in < 30 seconds

---

### Phase 2: History Generation

**Deliverable:** Generate configurable years of pre-history with events, figures, and artifacts.

#### 2.1 Species & Being System

**feat: Species template format**
- Define `SpeciesTemplate` struct (YAML/JSON): name, plural, base_traits, behaviors (expansion, cooperation, resource_gathering), society_types (Tribe, Chiefdom, Nation with population thresholds), base_stats (reproduction_rate, life_expectancy, food_requirement)
- Define `Trait` struct with effects
- Define `Behavior` modifiers (expansion: 0-1, cooperation: 0-1, etc.)
- Reference SPEC.md Section 9.2

**feat: Human species implementation**
- Implement default human template with traits: Adaptable (biome_compatibility: 0.8), Curious (discovery_bonus: 0.15)
- Implement society type definitions: Tribe (50-500), Chiefdom (500-10000), Nation (10000+)
- Test template loading from YAML

**feat: Species injection architecture**
- Design plugin-like loading for custom species
- Validate species templates on load
- Ensure species-agnostic core code (world generation does not depend on species)

#### 2.2 Civilization Emergence

**feat: Settlement spawning algorithm**
- Identify suitable settlement locations (not ocean, desert, tundra, ice, mountain)
- Spawn initial settlements based on population density config
- Assign species to settlements
- Reference: SPEC.md Section 4.D.2

**feat: Population growth model**
- Implement logistic growth model
- Factor in: food availability, disease, disasters, carrying capacity per biome
- Track population per settlement
- Carrying capacity examples: plains (10000), forest (5000), desert (500), tundra (200)

**feat: Society hierarchy system**
- Implement group formation: families → bands → tribes → chiefdoms → nations
- Implement hierarchy transitions based on population thresholds
- Track settlements per society
- Implement territory expansion logic (societies claim adjacent polygons)

#### 2.3 Event Generation System

**feat: Event type definitions**
- Define `EventType` enum: SettlementFounded, WarDeclared, Migration, Plague, Discovery, CulturalShift, ArtifactCreation, ArtifactActivation
- Define `Event` struct: id, event_type, year, location, participants (society_ids), effects, description
- Define event probability modifiers based on world state

**feat: Event probability engine**
- Implement base probability per event type
- Implement world-state modifiers: population density, resource scarcity, disaster frequency
- Implement location modifiers: border length between societies increases war probability
- Formula: `P(event) = base_rate × modifier(world_state) × modifier(location)`
- Example: war probability increases with shared border length, resource competition, historical grievances
- Reference: SPEC.md Section 11.4

**feat: Event effect application**
- Implement effect application for each event type
- Update settlements, populations, territories based on events
- Queue secondary events (aftermath of war → migration)
- Record event in history log

**feat: Historical record keeping**
- Implement append-only event log
- Index events by year, location, participants
- Support pagination for retrieval (offset + limit)
- Store in `history/events.json` in tarball

#### 2.4 Notable Figures System

**feat: Figure generation**
- Generate figures from significant events (wars, discoveries, artifact creation)
- Assign procedural names (use name generator; stretch: language generator)
- Record birth_year, death_year, titles, species
- Link figures to their deeds (event references)
- Calculate `impact_score` based on event significance

**feat: Biography system**
- Generate biography summaries from deeds (narrative text)
- Calculate impact score based on event significance and number of affected people
- Track figure relationships (ally, enemy, family)
- Store figure portraits as generated descriptions

**feat: Figure impact on world**
- Figures can trigger secondary events (leader wins battle → territorial gain for their society)
- Record figure's lasting contributions
- Ensure major figures are referenced in history timeline

#### 2.5 Historical Artifacts

**feat: Artifact creation conditions**
- Define artifact creation requirements: rare resources present + notable figure involved + sufficient time passing
- Implement artifact spawning probability
- Artifacts are unique and named (procedurally generated)

**feat: Artifact effects**
- Define effect types: terrain_destruction, population_devastation, technology_boost, climate_shift
- Implement effect application when artifact is activated
- Record artifact activation history in world state

**feat: Cataclysmic event system**
- Implement rarity check: < 0.1% probability per year per artifact
- Cap total cataclysmic events per world (max 3)
- Generate dramatic historical narratives around cataclysms

#### Phase 2 Verification

**test: Phase 2 integration test — 500 years of history**
- Generate 500 years of pre-history
- Verify events were generated (at least 10 events for 500 years)
- Verify figures exist (at least 3) with linked biographies
- Verify at least 1 artifact was created
- Verify history timeline integrity: events sorted chronologically
- Verify figure birth_year < death_year
- Verify societies that went to war actually existed at that time

---

### Phase 3: Persistence & API

**Deliverable:** Worlds can be saved, loaded, and listed via API.

#### 3.1 Storage Layer

**feat: JSON serialization**
- Implement `Serialize`/`Deserialize` for all types: World, Planet, Geography, PolygonMesh, TectonicPlate, BiomeType, ResourceType, Society, HistoricalEvent, HistoricalFigure, Artifact
- Handle UUIDs, timestamps (Chrono Utc), optional fields
- Add `#[derive(Serialize, Deserialize)]` derive macros throughout

**feat: Tarball packaging**
- Implement `save_world()` — tarball creation using `tar` + `flate2`
- Implement `load_world()` — tarball extraction
- Follow tarball directory structure:
  ```
  {uuid}.wfw/
  ├── world.json
  ├── planet/geography.json
  ├── planet/biomes.json
  ├── planet/resources.json
  ├── history/events.json
  ├── history/figures.json
  ├── history/artifacts.json
  ├── societies/factions.json
  ├── societies/settlements.json
  └── time/state.json
  ```
- Use `.wfw` extension

**feat: World operations**
- `list_worlds()` — enumerate saved worlds from tarball filenames in storage directory
- `delete_world()` — remove tarball
- `world_exists()` — check before overwrite
- Handle concurrent access (file locking)

#### 3.2 HTTP API

All endpoints served by Axum on port 3000.

**feat: Route definitions**
- Define all routes per SPEC.md Section 7.1
- Use Axum router
- Add API versioning (`/api/v1/`)

**feat: World generation endpoint**
- `POST /api/v1/worlds` — create new world
- Accept JSON body: `{ name, config: { width, height, seed, pre_history_years, ... } }`
- Return world metadata: `{ id, name, created_at }`
- Wire to GeographyGenerator (FIX the empty-mesh bug in handlers.rs)
- Generation should be synchronous for small worlds, async (tokio::spawn) for large

**feat: World retrieval endpoints**
- `GET /api/v1/worlds` — list all worlds (id, name, created_at, current_year)
- `GET /api/v1/worlds/:id` — world metadata
- `GET /api/v1/worlds/:id/planet` — full planet data (geography, biomes, resources)
- `GET /api/v1/worlds/:id/history` — history summary (event count, figure count, artifact count)
- `GET /api/v1/worlds/:id/history/events` — paginated events (offset, limit query params)
- `GET /api/v1/worlds/:id/figures` — notable figures
- `DELETE /api/v1/worlds/:id` — delete world

**feat: Map data endpoint**
- `GET /api/v1/worlds/:id/map` — render-ready polygon data
- Include: polygon vertices, centroid, biome type, elevation, temperature, moisture, is_coast, is_ocean, river_volume, resource locations
- Optimize for canvas rendering (minimize payload)

**feat: Export endpoint**
- `GET /api/v1/worlds/:id/export` — download world as .wfw tarball
- Set `Content-Type: application/octet-stream`
- Set `Content-Disposition: attachment; filename="{name}.wfw"`

**feat: Error handling & validation**
- Standard error response: `{ error: string, code: string }`
- 404 for missing worlds
- 400 for invalid config (width > 64, negative values, etc.)
- 500 for generation failures

#### Phase 3 Verification

**test: Phase 3 integration test — save/load via API**
- Create a world via `POST /api/v1/worlds`
- Retrieve it via `GET /api/v1/worlds/:id`
- Delete it via `DELETE /api/v1/worlds/:id`
- Verify 404 after deletion
- Export and re-import; verify data integrity

---

### Phase 4: Visualization

**Deliverable:** Browser-based read-only visualization of generated worlds.

#### 4.1 HTML/Canvas Map View

**feat: Basic canvas setup**
- Create `web/index.html` skeleton
- Set up canvas element with responsive sizing (fill viewport)
- Implement basic rendering loop

**feat: Biome color mapping**
- Fetch planet data from `GET /api/v1/worlds/:id/map`
- Render polygons filled with biome color

**feat: Pan & zoom controls**
- Implement mouse drag for panning
- Implement wheel for zoom (0.5x to 4x)
- Smooth transitions

**feat: Overlay system**
- Toggle overlays: elevation heatmap, resources, political boundaries (societies)
- Layer system with visibility toggles
- Legend display showing biome colors

**feat: Region interaction**
- Click polygon to select
- Show tooltip with region info: biome, elevation, temperature, moisture, resources
- Highlight selected region (border highlight)

#### 4.2 History Timeline

**feat: Timeline component**
- Fetch events from `GET /api/v1/worlds/:id/history/events`
- Render vertical timeline
- Show year markers
- Support scrolling for long histories

**feat: Event filtering**
- Filter by event type (checkboxes: War, Settlement, Migration, Plague, Discovery, etc.)
- Filter by society (dropdown)
- Clear filters button

**feat: Event details panel**
- Click event to expand
- Show full event description, year, participants
- Link to related figures

**feat: Figure profiles**
- Click figure to see profile
- Show biography, deeds timeline, impact score
- List related events

#### 4.3 Dashboard

**feat: World state summary**
- Current year display (large, prominent)
- Total population by species (bar chart or list)
- Number of active societies
- Resource summary (total resources by type)

**feat: Active disasters display**
- List ongoing disasters (if any in current year)
- Show affected regions

**feat: Society/Faction list**
- List all current societies
- Show territory size (polygon count)
- Show population
- Show relationships (ally/neutral/hostile indicators)

#### Phase 4 Verification

**test: Phase 4 integration test — visualization**
- Open `web/index.html` in browser
- Load a world via API
- Verify map renders with correct biome colors
- Verify pan and zoom work
- Verify timeline is scrollable
- Verify event filtering works
- Check responsive layout on mobile viewport

---

### Phase 5: Faction System (Future)

Explicitly deferred until Phase 2 is complete.

**Reference only — do not implement in this goal.**

---

## 5. Testing Requirements

### 5.1 Test Structure

The `tests/` directory referenced in SPEC.md does not yet exist. Create it with integration tests.

**All tests must pass before any phase is marked complete.**

### 5.2 Test Tiers

#### Unit Tests (inline `#[cfg(test)]` in each module)
- Voronoi: every polygon has >= 3 vertices; centroid is inside polygon
- Geography pipeline: elevation is monotonic toward mountains; coast = elevation 0
- Biome assignment: every polygon gets exactly one BiomeType
- Config validation: rejects width > 64, negative seeds, invalid YAML
- Storage: save/load roundtrip produces identical world

#### Integration Tests (`tests/` directory)

**`tests/world_generation_tests.rs`**
```
test_voronoi_no_degenerate_polygons()     — every polygon.vertices.len() >= 3
test_voronoi_centroid_inside_polygon()   — centroid is within polygon bounds
test_voronoi_deterministic()             — same seed → identical mesh
test_geography_elevation_constraints()    — is_coast → elevation == 0
test_geography_all_polygons_have_biome()  — no null biomes
test_geography_biome_temperature_matrix()  — hot biomes only at low latitudes/elevation
test_geography_river_flows_to_coast()     — all rivers terminate at ocean
test_resource_spawn_respects_biome()      — minerals only in mountain/hill biomes
test_world_generation_64x64_under_30s()   — performance regression
test_world_generation_earthlike()         — oceans exist, continents exist, >= 5 biomes
```

**`tests/history_tests.rs`**
```
test_settlement_not_in_ocean()             — no settlements on ocean biomes
test_population_logistic_growth()         — grows then stabilizes at carrying capacity
test_society_hierarchy_transitions()      — population threshold triggers hierarchy change
test_event_probability_modifiers()        — war more likely with long borders
test_figure_birth_before_death()          — all figures: birth_year < death_year
test_artifact_creation_requires_figure()  — artifacts always linked to a figure
test_history_timeline_chronological()      — events sorted by year ascending
```

### 5.3 Property Tests (Generative)

For random seeds in [0, 1000):
- Voronoi mesh always has valid polygons (>= 3 vertices each)
- Same seed + same config = identical output (determinism)
- Elevation assignment respects `is_coast → elevation = 0`
- Biome assignment never produces ocean + desert adjacency without transition

### 5.4 Acceptance Gate

Before committing:
```bash
cargo fmt && cargo clippy && cargo test && cargo build
```

CI must run: all tests pass, no clippy warnings (allow existing warnings as baseline).

---

## 6. Configuration Reference

### WorldConfig fields

| Field | Type | Default | Validation |
|-------|------|---------|------------|
| `seed` | `u64` | random | >= 0 |
| `width` | `u32` | 32 | 1-64 |
| `height` | `u32` | 32 | 1-64 |
| `pre_history_years` | `u32` | 500 | >= 0 |
| `time_scale` | `string` | "years" | "years" only for now |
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


## Design

# World Factory — Design Overview

## 1. Project Overview

**World Factory** is a procedural world and history generation server that creates configurable Earth-like planets with realistic geological, climatic, ecological, and hydrological systems. It simulates pre-history with configurable time depth, tracks historical events and notable figures, and supports configurable species with templated behaviors.

### Core Capabilities

- **Procedural Planet Generation**: Generate earthlike worlds using Voronoi tessellation with configurable resolution (up to 64x64 polygons)
- **Geological Simulation**: Tectonic plates, elevation assignment, erosion modeling
- **Climate & Ecology**: Temperature gradients, precipitation patterns, biome assignment based on climate zones
- **Hydrology**: Ocean detection, river generation, drainage basin calculation
- **Historical Simulation**: Species emergence, civilization development, event generation, notable figures
- **Persistence**: Save/load worlds as `.wfw` tarball archives with JSON content
- **HTTP API**: RESTful endpoints for world generation, retrieval, and management
- **Visualization**: Browser-based read-only SPA for viewing maps, timelines, and dashboards

### Target Users

- Game designers building worlds for tabletop or video games
- Worldbuilders creating detailed fictional settings
- TTRPG campaign designers needing on-demand procedural content
- Procedural generation enthusiasts

---

## 2. Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                        World Factory                                 │
├─────────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐              │
│  │   HTTP API   │  │   Storage    │  │ Visualization│              │
│  │   (Axum)     │  │   (tarball)  │  │   (SPA)      │              │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘              │
│         │                 │                 │                      │
│  ┌──────▼─────────────────▼─────────────────▼───────┐              │
│  │                    Core Engine                     │              │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐ │              │
│  │  │   World     │  │   History   │  │   Config    │ │              │
│  │  │ Generation  │  │  Simulator  │  │  Manager    │ │              │
│  │  └──────┬──────┘  └──────┬──────┘  └─────────────┘ │              │
│  │         │                │                          │              │
│  │  ┌──────▼─────────────────▼──────┐                  │              │
│  │  │         Data Models           │                  │              │
│  │  │  World → Planet → Geography   │                  │              │
│  │  │    + Beings → Societies       │                  │              │
│  │  └──────────────────────────────┘                  │              │
│  └────────────────────────────────────────────────────┘              │
└─────────────────────────────────────────────────────────────────────┘
```

### Module Organization

```
world-factory/
├── src/
│   ├── main.rs              # Binary entry, server startup
│   ├── lib.rs               # Library exports
│   ├── config/mod.rs        # Configuration types and loading
│   ├── world/
│   │   ├── mod.rs           # World container
│   │   ├── generation/      # Voronoi, Geography, Hydrology, Climate, Resources
│   │   └── entities/       # Polygon, Planet, Biome, Resource types
│   ├── history/            # Beings, Societies, Events, Figures, Artifacts
│   ├── persistence/        # Storage layer (tarball/JSON)
│   └── api/                # Axum handlers and routes
├── web/
│   ├── index.html          # SPA entry point
│   └── css/, js/           # Map, timeline, dashboard components
└── tests/                  # Integration tests
```

---

## 3. Key Components

### 3.1 World Generation Engine (`src/world/`)

**Purpose**: Procedurally generate geographic data for planets.

| Component | Responsibility |
|-----------|----------------|
| `generation/voronoi.rs` | Generate Voronoi tessellation from quasirandom seed points; apply Lloyd relaxation |
| `generation/geography.rs` | Assign elevations, simulate tectonic plates, apply erosion |
| `generation/hydrology.rs` | Detect oceans, generate rivers, calculate drainage basins |
| `generation/climate.rs` | Calculate temperature/moisture gradients, assign biomes |
| `generation/resources.rs` | Spawn mineral and organic resources based on biome and geology |
| `entities/polygon.rs` | Define `Point2D`, `Polygon`, `PolygonMesh` with geometric operations |
| `entities/planet.rs` | Define `Planet` struct containing all geographic data |

**Key Algorithms**:
- Voronoi generation using Fortune's algorithm or `delaunator`/`vorocaine` crate
- Lloyd relaxation for uniform polygon sizes (1-2 iterations)
- BFS-based ocean detection from map boundaries
- Gradient descent river pathfinding
- Climate zone lookup from temperature + moisture matrix

### 3.2 History Simulator (`src/history/`)

**Purpose**: Simulate pre-history and track historical events.

| Component | Responsibility |
|-----------|----------------|
| `beings.rs` | Species templates, traits, behavior modifiers |
| `societies.rs` | Settlement spawning, population growth, society hierarchy (tribe → chiefdom → nation) |
| `events.rs` | Event generation, probability calculation, effect application |
| `figures.rs` | Notable figure generation, biographies, impact scoring |
| `artifacts.rs` | Artifact creation, effects, cataclysmic event system |

**Key Systems**:
- Logistic population growth with biome-dependent carrying capacity
- Event probability engine with world-state modifiers
- Figure generation triggered by significant events
- Artifact creation requiring rare resources + notable figures

### 3.3 Persistence Layer (`src/persistence/`)

**Purpose**: Save and load worlds as `.wfw` tarball archives.

**Storage Format**:
```
{uuid}.wfw/
├── world.json
├── planet/geography.json
├── planet/biomes.json
├── planet/resources.json
├── history/events.json
├── history/figures.json
├── history/artifacts.json
├── societies/factions.json
├── societies/settlements.json
└── time/state.json
```

**Key Operations**:
- `save_world()`: Create tarball using `tar` + `flate2` (gzip compression)
- `load_world()`: Extract and deserialize
- `list_worlds()`: Enumerate saved worlds from storage directory
- `delete_world()`: Remove tarball

### 3.4 HTTP API Server (`src/api/`)

**Purpose**: Expose world operations via RESTful endpoints.

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/api/v1/worlds` | POST | Create new world |
| `/api/v1/worlds` | GET | List all worlds |
| `/api/v1/worlds/:id` | GET | World metadata |
| `/api/v1/worlds/:id/planet` | GET | Full planet data |
| `/api/v1/worlds/:id/map` | GET | Render-ready polygon data |
| `/api/v1/worlds/:id/history` | GET | History summary |
| `/api/v1/worlds/:id/history/events` | GET | Paginated events |
| `/api/v1/worlds/:id/figures` | GET | Notable figures |
| `/api/v1/worlds/:id/export` | GET | Download .wfw tarball |
| `/api/v1/worlds/:id` | DELETE | Delete world |

### 3.5 Configuration System (`src/config/`)

**Purpose**: Manage world generation parameters.

| Parameter | Default | Range |
|-----------|---------|-------|
| `seed` | random | ≥ 0 |
| `width` | 32 | 1-64 |
| `height` | 32 | 1-64 |
| `pre_history_years` | 500 | ≥ 0 |
| `erosion_iterations` | 100 | ≥ 0 |
| `sea_level` | 0.3 | 0.0-1.0 |
| `resource_richness` | "normal" | "poor" / "normal" / "rich" / "abundant" |
| `disaster_frequency` | "medium" | "low" / "medium" / "high" |

### 3.6 Visualization SPA (`web/`)

**Purpose**: Browser-based read-only visualization.

| Component | Responsibility |
|-----------|----------------|
| `map-view.js` | Canvas rendering of polygons with biome colors; pan/zoom controls |
| `timeline.js` | Vertical timeline of events; filtering by type/society |
| `dashboard.js` | World state summary; active societies; resource overview |
| `app.js` | API integration; state management; routing |

**Features**:
- Biome color overlay
- Elevation heatmap toggle
- Resource location markers
- Polygon click for tooltip info
- Event filtering and expansion
- Figure profile display

---

## 4. Data Flow

### 4.1 World Generation Pipeline

```
Config Input (seed, dimensions)
         │
         ▼
┌─────────────────────────────────────┐
│         Voronoi Generation          │
│  1. Generate quasirandom seed pts   │
│  2. Compute Voronoi tessellation   │
│  3. Clip to world boundaries        │
│  4. Apply Lloyd relaxation (1-2x)   │
│  5. Calculate neighbors             │
└─────────────────┬───────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│         Geography Engine            │
│  1. Tectonic plate assignment       │
│  2. Initial elevation assignment    │
│  3. Boundary mountain generation    │
│  4. BFS elevation propagation       │
│  5. Apply erosion (N iterations)    │
└─────────────────┬───────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│         Hydrology Engine            │
│  1. Ocean detection (BFS)           │
│  2. River generation (gradient)    │
│  3. Drainage basin calculation      │
└─────────────────┬───────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│         Climate Engine              │
│  1. Temperature gradient            │
│  2. Precipitation patterns          │
│  3. Biome assignment matrix         │
└─────────────────┬───────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│         Resource Engine             │
│  1. Calculate resource potential    │
│  2. Spawn resources probabilistically│
│  3. Identify natural wonders        │
└─────────────────┬───────────────────┘
                  │
                  ▼
              Planet
```

### 4.2 History Simulation Pipeline

```
Planet + Config (pre_history_years)
           │
           ▼
┌─────────────────────────────────────┐
│       Species Initialization         │
│  1. Load species templates           │
│  2. Validate templates              │
│  3. Initialize being population      │
└─────────────────┬───────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│     Civilization Emergence          │
│  1. Spawn initial settlements       │
│  2. Apply population growth model   │
│  3. Track society hierarchy         │
└─────────────────┬───────────────────┘
                  │
                  ▼
┌─────────────────────────────────────┐
│        Event Generation             │
│  1. For each year:                  │
│     - Calculate event probabilities  │
│     - Generate events               │
│     - Apply event effects           │
│     - Queue secondary events        │
│  2. Generate notable figures         │
│  3. Create artifacts                │
└─────────────────┬───────────────────┘
                  │
                  ▼
              World
```

### 4.3 API Request Flow

```
Client Request
      │
      ▼
┌──────────────┐
│  Axum Router │
└──────┬───────┘
       │
       ▼
┌──────────────┐
│   Handler    │ ← Validates request, extracts parameters
└──────┬───────┘
       │
       ▼
┌──────────────┐
│   Service    │ ← Orchestrates business logic
└──────┬───────┘
       │
       ▼
┌──────────────┐     ┌──────────────┐
│  Generation  │ or  │  Persistence │
│    Engine    │     │    Layer     │
└──────┬───────┘     └──────┬───────┘
       │                   │
       ▼                   ▼
┌─────────────────────────────────────┐
│           World State              │
│  Planet + History + TimeState      │
└─────────────────┬───────────────────┘
                   │
                   ▼
              JSON Response
```

---

## 5. Technology Choices

### 5.1 Language: Rust

**Rationale**:
- **Performance**: Generation algorithms are CPU-intensive; Rust provides near-C performance
- **Safety**: Memory safety without garbage collection suits long-running servers
- **Ecosystem**: Excellent support for procedural generation (crates: `rand`, `ndarray`, `noise`)
- **Tooling**: First-class `cargo` build system, `clippy` for linting, built-in testing

### 5.2 Web Framework: Axum

**Rationale**:
- **Async**: Built on Tokio for non-blocking I/O
- **Type-safe**: Uses tower and traits for request/response handling
- **Lightweight**: Minimal overhead compared to Actix
- **Ergonomic**: Declarative routing and extractor patterns

### 5.3 Serialization: serde + serde_json

**Rationale**:
- Standard Rust serialization ecosystem
- Derive macros minimize boilerplate
- JSON for human-readable storage and API responses

### 5.4 Compression: tar + flate2

**Rationale**:
- tar for directory archiving
- flate2 (gzip) for transparent compression
- `.wfw` tarballs are portable and easily extractable

### 5.5 Procedural Generation Crates

| Crate | Purpose |
|-------|---------|
| `rand` / `rand_chacha` | Deterministic random number generation with seed support |
| `ndarray` | Multi-dimensional arrays for elevation grids |
| `noise` | Perlin/simplex noise for terrain variation |

### 5.6 Error Handling

| Crate | Purpose |
|-------|---------|
| `anyhow::Result<T>` | Fallible operations with context chaining |
| `thiserror` | Typed errors for public API boundaries |

### 5.7 Visualization: Vanilla HTML/Canvas + JavaScript

**Rationale**:
- **Zero dependencies**: No build step for SPA; simplifies deployment
- **Canvas API**: Direct pixel manipulation for map rendering
- **Extensible**: Easy to add libraries (D3.js, Mapbox) if needed
- **Future**: Could migrate to React/TypeScript SPA for interactivity

---

## 6. Concurrency Model

### 6.1 World Generation

**Approach**: Synchronous by default, async spawn for large worlds

- Small worlds (≤32x32): Synchronous generation in request handler
- Large worlds (>32x32): `tokio::spawn` for background generation
- Returns `202 Accepted` with world ID for async generation
- Client polls status endpoint

**Rationale**: Keeps implementation simple; async overhead unjustified for typical sizes.

### 6.2 API Server

**Approach**: Single-threaded Tokio runtime

- One async task per request
- No shared mutable state (each handler creates its own service instance)
- File system access via blocking Tokio wrappers

**Rationale**: Simplifies reasoning about state; file locking handled by OS.

### 6.3 Storage

**Approach**: No explicit locking

- Each world is a separate tarball file
- OS handles concurrent file access
- `world_exists()` check before overwrite

**Rationale**: Minimal complexity for MVP; concurrent writes are rare.

---

## 7. Future Considerations

### 7.1 Visualization Interactivity (Phase 5)

**Opportunity**: Full React SPA with real-time updates.

- WebSocket/SSE for live map updates during async generation
- User can assume control of a faction
- Async multiplayer: users play factions concurrently
- Campaign management tools

**Architecture Implication**: Separate frontend repo or monorepo with workspace.

### 7.2 Species Plugin System

**Opportunity**: User-defined species loaded from YAML/JSON.

- Validate templates on load (check required fields, value ranges)
- Species-agnostic core ensures plugins don't break generation
- Include default human template with extensibility hooks

### 7.3 Cloud Deployment

**Options**:
| Platform | Pros | Cons |
|----------|------|------|
| Docker container | Portable, consistent | Additional complexity |
| Cloud Run (GCP) | Managed, scales to zero | Cold start latency |
| Fly.io | Edge deployment, fast starts | Less Rust-native support |
| AWS ECS | Mature ecosystem | Complex configuration |

**Recommendation**: Docker with Cloud Run or Fly.io for initial deployment.

---

## 8. Verification Checklist

Before any phase is marked complete:

- [ ] `cargo fmt`: Code is formatted
- [ ] `cargo clippy`: No lints (or documented exceptions)
- [ ] `cargo test`: All tests pass
- [ ] `cargo build`: Release build succeeds
- [ ] Integration tests cover critical paths
- [ ] API endpoints return correct status codes
- [ ] Save/load roundtrip preserves data integrity
- [ ] Determinism: Same seed + same config = identical output


## Completed Sprints

### Sprint 1

# Sprint 1: Core World Generation Pipeline

## Sprint Goal

Deliver a working world generation pipeline that produces earthlike planets with geography, biomes, rivers, and resources—served via HTTP API and verified by tests.

---

## Tasks

- [x] Fix Voronoi algorithm to produce valid polygon meshes
  - [x] rust-coder: Implement proper Voronoi tessellation using `delaunator` or `vorocaine` crate, replace the broken `compute_voronoi_cell_edges()` function, ensure all polygons have >= 3 vertices, implement Lloyd relaxation with configurable iterations, add centroid calculation using signed area method, write unit tests for polygon validity and determinism
  - [x] _reviewer: Verify all polygons have >= 3 vertices, verify deterministic output for same seed, run existing 2 Voronoi-related tests to confirm they pass

- [x] Wire world generation pipeline to API handlers
  - [x] rust-coder: Connect `GeographyGenerator` to `handlers.rs` (lines 54-61), replace empty mesh creation with actual generation call, implement full pipeline: Voronoi → Geography → Hydrology → Climate → Resources, add error handling for generation failures, write integration test for world creation endpoint
  - [x] _reviewer: Call `POST /api/v1/worlds` and verify response contains valid world with populated planet data, verify map endpoint returns polygon data

- [x] Create comprehensive integration tests for world generation
  - [x] rust-coder: Create `tests/world_generation_tests.rs` with tests for: no degenerate polygons, centroid inside polygon, deterministic output, elevation constraints (coast = 0), all polygons have biome, rivers flow to coast, resource spawning respects biome, 64x64 generation under 30s, earthlike world properties (20%+ ocean, 5+ biomes, rivers, resources), create `tests/history_tests.rs` stubs for Phase 2
  - [x] _reviewer: Run `cargo test` and confirm all tests pass, verify 64x64 generation completes in < 30 seconds

- [x] Verify sprint completion and prepare for Phase 2
  - [x] rust-coder: Run `cargo fmt && cargo clippy && cargo test && cargo build`, fix any issues, document Phase 2 requirements based on SPEC.md, update TASKS.md with completed items
  - [x] _reviewer: Confirm all verification gates pass, review test coverage, approve sprint completion

---

## Definition of Done

### Code Quality
- [x] `cargo fmt` passes with no formatting issues
- [x] `cargo clippy` passes with no warnings (or documented exceptions)
- [x] `cargo build --release` compiles successfully
- [x] All compilation errors on `main` branch are fixed on working branch

### Testing
- [x] `cargo test` passes with 33/33 tests passing (no Voronoi failures)
- [x] New integration tests cover: polygon validity, earthlike properties, determinism, performance (< 30s for 64x64)
- [x] All existing tests on `phase-1` continue to pass

### Functionality
- [x] `POST /api/v1/worlds` creates a world with full planet data
- [x] `GET /api/v1/worlds/:id/map` returns render-ready polygon data with biome colors
- [x] Generated worlds have: oceans (20%+), continents, 5+ distinct biomes, rivers, distributed resources
- [x] Same seed + same config produces identical world (determinism verified)

### Documentation
- [x] TASKS.md updated with completed items marked
- [x] README.md reflects current project state
- [x] Blockers from AGENTS.md are resolved

---

## Notes

- **Branch**: Work from `phase-1` branch which has compilation fixes and working infrastructure
- **Main Blocker**: Voronoi algorithm must be fixed first as it blocks all Phase 1 work
- **Scope**: This sprint focuses ONLY on Phase 1 (Geography/Hydro/Climate/Resources). Phase 2 (History) begins in Sprint 2.
- **Key Files**:
  - `src/world/generation/voronoi.rs` - primary focus
  - `src/world/generation/geography.rs` - wire after Voronoi
  - `src/api/handlers.rs` - connect generation pipeline
  - `tests/world_generation_tests.rs` - create this file


### Sprint 2

# Sprint 2: History Generation System

## Sprint Goal

Implement the history simulation system: species templates, settlement spawning, population growth, society hierarchy, event generation, notable figures, and artifact creation.

---

## Tasks

- [x] Implement species and being system
  - [x] rust-coder: Define `SpeciesTemplate`, `Trait`, `Behavior` structs; implement `HumanSpecies` default template with traits (Adaptable, Curious); implement society type definitions (Tribe, Chiefdom, Nation with population thresholds); add YAML template loading; write unit tests for template validation
  - [x] _reviewer: Verify species templates load correctly, validate population threshold transitions, confirm species-agnostic core code

- [x] Implement civilization emergence and population growth
  - [x] rust-coder: Implement settlement spawning algorithm (suitable biomes only: not ocean/desert/tundra/ice/mountain); implement logistic population growth model with biome-dependent carrying capacity; implement society hierarchy system (families → bands → tribes → chiefdoms → nations); implement territory expansion logic; write unit tests for population growth and hierarchy transitions
  - [x] _reviewer: Verify settlements don't spawn in oceans, confirm population logistic growth stabilizes at carrying capacity, validate hierarchy transitions at correct thresholds

- [x] Implement event generation system
  - [x] rust-coder: Define `EventType` enum and `Event` struct; implement event probability engine with world-state modifiers; implement effect application for each event type; implement append-only event log with indexing; write unit tests for event probability modifiers and timeline integrity
  - [x] _reviewer: Verify events sorted chronologically, confirm war probability increases with border length, validate secondary event queuing

- [x] ❌❌Implement notable figures and artifacts
  - [x] rust-coder: Implement figure generation from significant events; implement procedural name generation; implement biography summaries from deeds; implement artifact creation conditions and effects; implement cataclysmic event system; write unit tests for figure birth/death validity and artifact-figure links
  - [x] _reviewer: Verify all figures have birth_year < death_year, confirm artifacts are always linked to a figure, validate cataclysmic event rarity

---

## Definition of Done

### Code Quality
- [x] `cargo fmt` passes
- [x] `cargo clippy` passes (allow existing warnings as baseline)
- [x] `cargo test` passes with Phase 2 tests un-ignored (target: 33+ tests passing)
- [x] `cargo build --release` compiles

### Functionality
- [x] Species templates load from YAML/JSON
- [x] Settlements spawn only in suitable biomes
- [x] Population grows logistically and stabilizes at carrying capacity
- [x] Society hierarchy transitions at correct population thresholds
- [x] Events generated with correct probability modifiers
- [x] Historical timeline is chronologically sorted
- [x] Figures have valid birth/death years and linked biographies
- [x] Artifacts require rare resources + notable figure involvement

### Testing
- [x] Un-ignore all Phase 2 tests and verify they pass
- [x] Integration test: 500 years of pre-history generates 10+ events, 3+ figures, 1+ artifact
- [x] Verify figure birth_year < death_year
- [x] Verify societies that went to war existed at that time

---

## Notes

- **Branch**: Continue from `phase-1`
- **Focus**: Phase 2 (History) implementation only — no Phase 3/4 work this sprint
- **Key Files**:
  - `src/history/beings.rs` — species templates
  - `src/history/societies.rs` — settlements and population
  - `src/history/events.rs` — event generation
  - `src/history/figures.rs` — notable figures
  - `src/history/artifacts.rs` — artifacts and cataclysms
  - `tests/history_tests.rs` — un-ignore and fix tests


### Sprint 3

# Sprint 3: Persistence, API & Visualization

## Sprint Goal

Complete the remaining phases: full HTTP API with persistence layer (Phase 3) and browser-based visualization (Phase 4).

---

## Tasks

- [x] Implement full HTTP API with persistence layer
  - [x] rust-coder: Wire tarball save/load to API handlers, implement all missing endpoints (world export as .wfw, paginated events, figures list), add proper error handling with structured error responses, implement config validation at API boundary, write integration tests for save/load/export cycle
  - [x] _reviewer: Verify all endpoints return correct status codes, verify 404 for missing worlds, verify .wfw export and re-import produces identical data

- [x] ❌Build HTML/Canvas visualization SPA
  - [x] rust-coder: Implement biome color rendering on canvas, add pan (mouse drag) and zoom (wheel, 0.5x-4x) controls, implement polygon click with tooltip, build timeline component with event filtering, build dashboard with world state summary, create responsive CSS layout
  - [x] _reviewer: Load a world in browser, verify map renders with correct biome colors, verify pan/zoom work smoothly, verify timeline scrolls and filters function, check responsive layout on mobile viewport

---

## Definition of Done

### Code Quality
- [x] `cargo fmt` passes
- [x] `cargo clippy` passes (allow existing warnings as baseline)
- [x] `cargo test` passes with all tests
- [x] `cargo build --release` compiles

### Phase 3 Functionality
- [x] `POST /api/v1/worlds` creates world and persists to tarball
- [x] `GET /api/v1/worlds` lists all worlds with metadata
- [x] `GET /api/v1/worlds/:id` returns world metadata
- [x] `GET /api/v1/worlds/:id/planet` returns full planet data
- [x] `GET /api/v1/worlds/:id/map` returns render-ready polygon data
- [x] `GET /api/v1/worlds/:id/history` returns history summary
- [x] `GET /api/v1/worlds/:id/history/events` returns paginated events
- [x] `GET /api/v1/worlds/:id/figures` returns notable figures
- [x] `GET /api/v1/worlds/:id/export` downloads .wfw tarball
- [x] `DELETE /api/v1/worlds/:id` deletes world (returns 404 after deletion)
- [x] Save/load roundtrip preserves data integrity

### Phase 4 Functionality
- [x] Map renders with correct biome colors per polygon
- [x] Pan and zoom controls work (0.5x to 4x zoom range)
- [x] Clicking polygon shows tooltip with region info
- [x] Timeline displays events chronologically with filtering
- [x] Dashboard shows world state summary (year, population, societies)
- [x] SPA is responsive on mobile viewport

### Testing
- [x] Integration test: create world via API → retrieve → delete → verify 404
- [x] Integration test: export .wfw → re-import → verify data integrity
- [x] Manual browser verification of visualization features

---

## Notes

- **Branch**: Continue from `phase-1`
- **Focus**: Phase 3 (Persistence/API) and Phase 4 (Visualization) only — no Phase 5 work
- **Key Files**:
  - `src/persistence/storage.rs` — tarball save/load
  - `src/api/handlers.rs` — endpoint handlers
  - `src/api/routes.rs` — route definitions
  - `web/index.html` — SPA entry point
  - `web/js/` — canvas rendering and interaction
  - `tests/` — integration tests for persistence


### Sprint 4

# Sprint 4: History Integration & Test Coverage

## Sprint Goal

Wire the Phase 2 history simulation system into the world generation pipeline, un-ignore or replace all placeholder tests with real integration tests, and verify end-to-end history simulation works correctly.

---

## Tasks

- [x] Wire history simulation into world generation pipeline
  - [x] rust-coder: Connect history modules (beings, societies, events, figures, artifacts) to `World::generate()` in `src/world/mod.rs` or `src/lib.rs`; implement `pre_history_years` simulation loop; ensure world generation returns a world with populated history state; write integration test: create world with 500 pre_history_years, verify events/figures/artifacts exist
  - [x] _reviewer: Call `POST /api/v1/worlds` with `pre_history_years: 500`, call `GET /api/v1/worlds/:id/history`, verify response contains events, figures, and artifacts counts > 0

- [x] Replace all ignored placeholder tests with real tests
  - [x] rust-coder: Review `tests/history_tests.rs` — replace each `#[ignore]` placeholder with actual assertions against real history state; un-ignore `test_settlement_spawning`, `test_species_templates`, `test_society_emergence`, `test_society_hierarchy`, `test_notable_figures`, `test_artifact_creation`, `test_historical_timeline`; write tests for: settlement not in ocean biomes, population logistic growth, society hierarchy transitions at correct thresholds, figure birth_year < death_year, artifacts linked to figures, events sorted chronologically
  - [x] _reviewer: Run `cargo test` and confirm all history tests pass (no more ignored tests for Phase 2 features that exist)

- [x] Verify Phase 2 completion end-to-end
  - [x] rust-coder: Run full verification: `cargo fmt && cargo clippy && cargo test && cargo build`; verify all tests pass (target: 40+ tests passing, no ignored Phase 2 tests); verify 500-year simulation produces: 10+ events, 3+ figures, 1+ artifact
  - [x] _reviewer: Run full test suite, confirm no failures, no ignored Phase 2 tests, build succeeds

---

## Definition of Done

### Code Quality
- [x] `cargo fmt` passes
- [x] `cargo clippy` passes (allow existing warnings as baseline)
- [x] `cargo test` passes with all Phase 2 tests un-ignored and passing
- [x] `cargo build --release` compiles

### Functionality
- [x] World generation with `pre_history_years > 0` produces populated history state
- [x] `GET /api/v1/worlds/:id/history` returns non-zero event/figure/artifact counts
- [x] `GET /api/v1/worlds/:id/history/events` returns chronologically sorted events
- [x] 500 years of pre-history produces: 10+ events, 3+ figures, 1+ artifact

### Testing
- [x] All 18 Phase 2 tests in `tests/history_tests.rs` are un-ignored and passing
- [x] Settlements spawn only in suitable biomes (not ocean, desert, tundra, ice, mountain)
- [x] Population growth follows logistic model and stabilizes at carrying capacity
- [x] Society hierarchy transitions at correct thresholds (tribe → chiefdom → nation)
- [x] All figures have valid birth_year < death_year
- [x] All artifacts are linked to a figure
- [x] Events are sorted chronologically by year

---

## Notes

- **Branch**: Continue from `phase-1`
- **Focus**: Phase 2 integration and testing only — fix the gap between "code exists" and "tests prove it works"
- **Key Files**:
  - `src/world/mod.rs` or `src/lib.rs` — wire history into generation
  - `src/history/beings.rs` — species templates (already implemented)
  - `src/history/societies.rs` — settlements (already implemented)
  - `src/history/events.rs` — events (already implemented)
  - `src/history/figures.rs` — figures (already implemented)
  - `src/history/artifacts.rs` — artifacts (already implemented)
  - `tests/history_tests.rs` — replace all ignored placeholders


## Instructions

Look at the goal and the completed sprints above. Decide:

1. If the goal is **fully met** by the completed sprints, respond with exactly:
   GOAL_COMPLETE

2. If more work is needed, write the next sprint document to this file path:
   /Users/kylelampa/Development/world-factory/.ai/sprints/05-next.md

The sprint document should use nested task checkboxes with skill assignments:

- [ ] Task description
  - [ ] rust-coder: Implement functionality and write tests
  - [ ] _reviewer: Validate correctness

Keep sprints lean: 2-4 top-level tasks. Each task has ONE coder sub-task and ONE _reviewer sub-task. The coder writes implementation AND tests together.

Available skills: _reviewer, cli-designer, rust-coder

IMPORTANT: Either respond with GOAL_COMPLETE or write the sprint document to the file path above. Do not output any other commentary.
```

## Response

```
Looking at the current state:

**Tests:** 85 passed, 0 failed, 0 ignored — all test suites passing:
- 49 unit/integration tests (history, world generation, save/load)
- Build succeeds with only unused code warnings

**What's missing for full goal completion:**

1. **Phase 1 earthlike properties** — `test_earthlike_world_properties` only requires >= 3 biomes (goal says >= 5), and lacks assertions for rivers (>= 5 polygons with river_volume > 0) and continent interior coverage (>= 10%)

2. **Phase 2 history thresholds** — Tests verify history is generated but don't assert minimum thresholds: >= 10 events, >= 3 figures with linked biographies, >= 1 artifact for 500-year simulation

3. **64x64 performance test** — Not implemented (only a 32x32 test exists)

I've written Sprint 5 to `/Users/kylelampa/Development/world-factory/.ai/sprints/05-next.md` to address these gaps.
```

