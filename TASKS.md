# World Factory - Task Breakdown

> **Current Status (as of April 2026)**
> - **Branch:** main (phase 1 work-in-progress)
> - **Build:** Compiles successfully (`cargo build`)
> - **Tests:** 31/33 passing (2 Voronoi-related failures are algorithmic, not compilation)
> - **Server:** Runs on port 8080 (`cargo run`)
> - **Storage:** Works (tarball .wfw format with gzip)
> - **API:** Basic CRUD endpoints + map data endpoint (placeholder generation in handlers.rs)
>
> **Known Issues:**
> 1. **Voronoi algorithm** - `compute_voronoi_cell_edges()` produces polygons with <3 vertices that get filtered. Affects `test_voronoi_mesh_generation` and `test_geography_generation`. Needs proper Fortune's algorithm or `vorocaine` crate.
> 2. **World generation not wired** - API handlers create empty mesh (no GeographyGenerator invocation yet). Line 54-61 in handlers.rs is TODO.
>
> **Key Files:**
> - `src/world/generation/voronoi.rs` - Voronoi polygon generation (issue here)
> - `src/world/generation/geography.rs` - GeographyGenerator (depends on Voronoi)
> - `src/api/handlers.rs` - API handlers (TODO: wire up generation)
> - `src/persistence/storage.rs` - tarball storage (working)
>
> **Rust Toolchain:** Installed via `mise install rust`. Verify with `cargo --version`.

---

This document breaks down the implementation into digestible tasks for agent-based collaboration. Each task should be completable by a single agent in 1-3 days of work.

---

## Phase 1: Core World Generation

### 1.1 Project Foundation

**Task 1.1.1: Initialize Rust Project Structure**
```
Owner: Any agent
Dependencies: None
Status: Complete
```
- Create `Cargo.toml` with workspace configuration
- Set up basic directory structure per SPEC.md Section 10
- Add dependencies: `tokio`, `axum`, `serde`, `serde_json`, `uuid`
- Create `src/main.rs` with minimal HTTP server skeleton
- Verify `cargo build` succeeds

**Task 1.1.2: Configuration System**
```
Owner: Any agent
Dependencies: 1.1.1
Status: Complete
```
- Create `src/config/mod.rs`
- Define `WorldConfig` struct matching SPEC.md Section 9.1
- Implement YAML config file loading
- Add default configuration values
- Implement config validation (e.g., width/height <= 64)

**Task 1.1.3: Storage Directory Management**
```
Owner: Any agent
Dependencies: 1.1.1
Status: Complete
```
- Create storage directory (`~/.world-factory/worlds/`)
- Implement `list_worlds()`, `get_world_path()` utilities
- Handle permissions and errors gracefully
- Add `WORLD_FACTORY_DIR` environment variable override

---

### 1.2 Data Entities (Shared Types)

**Task 1.2.1: Polygon & Mesh Types**
```
Owner: Any agent
Dependencies: 1.1.1
Status: Complete (algorithmic issues remain)
```
- Define `Polygon` struct with vertices, centroid, neighbors
- Define `PolygonMesh` collection type
- Define `Point2D` and `BoundingBox` types
- Implement basic geometric operations (distance, area, perimeter)
- Location: `src/world/entities/polygon.rs`

**Task 1.2.2: Planet & Geography Types**
```
Owner: Any agent
Dependencies: 1.2.1
Status: Complete
```
- Define `Elevation`, `Temperature`, `Precipitation`, `Drainage` types
- Define `TectonicPlate` struct with boundaries
- Define `Planet` struct (container for all geographic data)
- Define `Geography` component
- Location: `src/world/entities/planet.rs`

**Task 1.2.3: Biome & Resource Types**
```
Owner: Any agent
Dependencies: 1.2.2
Status: Complete
```
- Define `BiomeType` enum (TropicalRainforest, Desert, Tundra, etc.)
- Define `ClimateZone` enum
- Define `ResourceType` enum (Iron, Copper, Coal, Fish, etc.)
- Define `Resource` struct with location, quantity, accessibility
- Location: `src/world/entities/biome.rs` and `resource.rs`

---

### 1.3 Voronoi Geography Engine

**Task 1.3.1: Voronoi Diagram Generation**
```
Owner: Geography specialist
Dependencies: 1.2.1
Status: In Progress (algorithmic issues)
```
- Implement Fortune's algorithm or use `delaunator` crate
- Generate Voronoi from seed points
- Clip to world boundaries (rectangle)
- Return polygon mesh with neighbor relationships
- Reference: SPEC.md Section 3.A.1
- NOTE: Current simplified implementation produces degenerate polygons (< 3 vertices)
  that get filtered, resulting in fewer polygons than requested. Needs proper algorithm.

**Task 1.3.2: Lloyd Relaxation**
```
Owner: Geography specialist
Dependencies: 1.3.1
Status: Blocked (depends on 1.3.1)
```
- Implement centroid calculation for polygons
- Implement iterative relaxation (1-2 iterations)
- Verify polygon sizes become more uniform
- Expose relaxation count as config parameter

**Task 1.3.3: Elevation Assignment**
```
Owner: Geography specialist
Dependencies: 1.3.2
Status: Blocked (depends on 1.3.1)
```
- Implement distance-from-coastline elevation (graph-based)
- Assign coastal polygons elevation = 0
- Mountains at maximum distance from coast
- Ensure monotonic elevation paths (uphill = toward mountains)
- Reference: SPEC.md Section 3.A.2

**Task 1.3.4: Tectonic Plate Simulation**
```
Owner: Geography specialist
Dependencies: 1.3.3
Status: Blocked
```
- Group polygons into 5-10 plates
- Identify plate boundaries (adjacent different plates)
- Apply elevation changes at boundaries (+mountains)
- Mark some boundary regions for volcanic activity
- Reference: SPEC.md Section 3.A.2, "Simplified Tectonic Simulation"

**Task 1.3.5: Erosion Simulation**
```
Owner: Geography specialist
Dependencies: 1.3.4
Status: Blocked
```
- Implement basic fluvial erosion along rivers
- Calculate water volume based on drainage area
- Erode terrain proportional to water volume and gradient
- Make iterations configurable (default: 100)
- Reference: SPEC.md Section 3.A.2, "Erosion Model"

---

### 1.4 Hydrology Engine

**Task 1.4.1: Ocean Detection**
```
Owner: Hydrology specialist
Dependencies: 1.3.3
Status: Blocked
```
- Identify ocean regions (connected to map edges at low elevation)
- Use flood-fill from map boundaries
- Mark ocean polygons

**Task 1.4.2: River Generation**
```
Owner: Hydrology specialist
Dependencies: 1.4.1
Status: Blocked
```
- Implement gradient descent pathfinding from high elevation to coast
- Generate rivers starting from mountain peaks or lakes
- Rivers merge when they meet (larger river downstream)
- Store river paths per polygon
- Reference: SPEC.md Section 3.A.3

**Task 1.4.3: Drainage Basin Calculation**
```
Owner: Hydrology specialist
Dependencies: 1.4.2
Status: Blocked
```
- Calculate which ocean each polygon drains to
- Assign drainage basin IDs
- Calculate basin sizes (affects river volume)
- Store groundwater stores per polygon

---

### 1.5 Climate & Biome Engine

**Task 1.5.1: Climate Zone Calculation**
```
Owner: Climate specialist
Dependencies: 1.3.3, 1.4.1
Status: Blocked
```
- Define climate zones based on latitude and elevation
- Implement temperature gradient (colder at poles, higher elevation)
- Implement precipitation patterns (prevailing winds, rain shadows)
- Reference: SPEC.md Section 3.A.4

**Task 1.5.2: Biome Assignment Matrix**
```
Owner: Climate specialist
Dependencies: 1.5.1
Status: Blocked
```
- Define biome assignment rules (temperature + precipitation)
- Implement matrix lookup
- Apply elevation adjustments (alpine biomes at high elevation)
- Ensure biome transitions are geographically coherent
- Reference: SPEC.md Section 3.A.5 and Biome section in SPEC.md

---

### 1.6 Resource System

**Task 1.6.1: Resource Definitions**
```
Owner: Resources specialist
Dependencies: 1.2.3, 1.5.2
Status: Blocked
```
- Define all `ResourceType` variants with metadata
- Define biome affinity per resource (mountains -> minerals)
- Define rarity factors
- Location: `src/world/entities/resource.rs`

**Task 1.6.2: Resource Spawning Algorithm**
```
Owner: Resources specialist
Dependencies: 1.6.1
Status: Blocked
```
- For each polygon, calculate resource potential based on:
  - Biome type
  - Geology (plate boundaries = more minerals)
  - Age (older regions accumulate more)
- Spawn resources probabilistically
- Apply quantity based on richness config
- Reference: SPEC.md Section 3.B

**Task 1.6.3: Natural Wonders Generation**
```
Owner: Resources specialist
Dependencies: 1.6.2
Status: Blocked
```
- Identify unique geographic combinations
- Spawn natural wonders (Grand Canyon analog, etc.)
- Mark wonder locations in world state

---

### Phase 1 Verification

**Task 1.7.1: Phase 1 Integration Test**
```
Owner: Any agent
Dependencies: All 1.x tasks
Status: In Progress
```
- Write integration test that generates a 64x64 world
- Verify all components are populated
- Verify planet is earthlike (oceans, continents, varied biomes)
- Measure generation time (target: < 30 seconds)
- KNOWN ISSUE: 2 Voronoi-related tests failing due to degenerate polygon generation
  - `test_voronoi_mesh_generation`: mesh.len() < 50 (expected > 50 out of 64 seeds)
  - `test_geography_generation`: biomes HashMap empty (downstream of Voronoi failure)
  - Root cause: `compute_voronoi_cell_edges()` produces polygons with <3 vertices that get filtered

---

## Phase 2: History Generation

### 2.1 Species & Being System

**Task 2.1.1: Species Template Format**
```
Owner: History specialist
Dependencies: 1.2.3
Status: Blocked
```
- Define `SpeciesTemplate` struct (YAML/JSON)
- Define `Trait` struct with effects
- Define `Behavior` modifiers (expansion, cooperation, etc.)
- Reference SPEC.md Section 9.2

**Task 2.1.2: Human Species Implementation**
```
Owner: History specialist
Dependencies: 2.1.1
Status: Blocked
```
- Implement default human template
- Implement trait effects (Adaptable, Curious)
- Implement society type definitions (Tribe, Chiefdom, Nation)
- Test template loading

**Task 2.1.3: Species Injection Architecture**
```
Owner: History specialist
Dependencies: 2.1.2
Status: Blocked
```
- Design plugin-like loading for custom species
- Validate species templates on load
- Ensure species-agnostic core code

---

### 2.2 Civilization Emergence

**Task 2.2.1: Settlement Spawning Algorithm**
```
Owner: Civilization specialist
Dependencies: 2.1.2, 1.5.2, 1.6.2
Status: Blocked
```
- Identify suitable settlement locations (not ocean, desert, tundra)
- Spawn initial settlements based on population density config
- Assign species to settlements
- Reference: SPEC.md Section 4.D.2

**Task 2.2.2: Population Growth Model**
```
Owner: Civilization specialist
Dependencies: 2.2.1
Status: Blocked
```
- Implement logistic growth model
- Factor in: food availability, disease, disasters
- Track population per settlement
- Implement carrying capacity per biome

**Task 2.2.3: Society Hierarchy System**
```
Owner: Civilization specialist
Dependencies: 2.2.2
Status: Blocked
```
- Implement group formation (families -> bands -> tribes)
- Implement hierarchy transitions
- Track settlements per society
- Implement territory expansion logic
- Reference: SPEC.md Section 4.D.2

---

### 2.3 Event Generation System

**Task 2.3.1: Event Type Definitions**
```
Owner: Events specialist
Dependencies: 2.2.3
Status: Blocked
```
- Define `EventType` enum (SettlementFounded, WarDeclared, Migration, Plague, Discovery, etc.)
- Define `Event` struct with timestamp, location, participants, effects
- Define event probability modifiers based on world state

**Task 2.3.2: Event Probability Engine**
```
Owner: Events specialist
Dependencies: 2.3.1
Status: Blocked
```
- Implement base probability per event type
- Implement world-state modifiers
- Implement location modifiers
- Example: war probability increases with border length and resource competition
- Reference: SPEC.md Section 11.4

**Task 2.3.3: Event Effect Application**
```
Owner: Events specialist
Dependencies: 2.3.2
Status: Blocked
```
- Implement effect application for each event type
- Update settlements, populations, territories
- Queue secondary events (aftermath of war, etc.)
- Record event in history log

**Task 2.3.4: Historical Record Keeping**
```
Owner: Events specialist
Dependencies: 2.3.3
Status: Blocked
```
- Implement append-only event log
- Index events by year, location, participants
- Support pagination for retrieval
- Store in `history/events.json`

---

### 2.4 Notable Figures System

**Task 2.4.1: Figure Generation**
```
Owner: Figures specialist
Dependencies: 2.3.3
Status: Blocked
```
- Generate figures from significant events
- Assign name (procedural name generator - stretch: language generator)
- Record birth year, death year, titles
- Link figures to their deeds

**Task 2.4.2: Biography System**
```
Owner: Figures specialist
Dependencies: 2.4.1
Status: Blocked
```
- Generate biography summaries from deeds
- Calculate impact score based on event significance
- Track figure relationships (ally, enemy, family)

**Task 2.4.3: Figure Impact on World**
```
Owner: Figures specialist
Dependencies: 2.4.2
Status: Blocked
```
- Figures can trigger events (leader wins battle -> territorial gain)
- Record figure's lasting contributions
- Ensure major figures are remembered in history

---

### 2.5 Historical Artifacts

**Task 2.5.1: Artifact Creation Conditions**
```
Owner: Artifacts specialist
Dependencies: 2.4.1, 1.6.2
Status: Blocked
```
- Define artifact creation requirements
  - Rare resources present
  - Notable figure involved
  - Time passing
- Implement artifact spawning probability

**Task 2.5.2: Artifact Effects**
```
Owner: Artifacts specialist
Dependencies: 2.5.1
Status: Blocked
```
- Define effect types (terrain destruction, population devastation, technology boost)
- Implement effect application
- Record artifact activation history

**Task 2.5.3: Cataclysmic Event System**
```
Owner: Artifacts specialist
Dependencies: 2.5.2
Status: Blocked
```
- Implement rarity check (< 0.1% per year per artifact)
- Cap total cataclysmic events per world
- Generate dramatic historical narratives around cataclysms

---

### Phase 2 Verification

**Task 2.6.1: Phase 2 Integration Test**
```
Owner: Any agent
Dependencies: All 2.x tasks
Status: Blocked
```
- Generate 500 years of pre-history
- Verify events were generated
- Verify figures exist with linked biographies
- Verify artifacts created (some rare)
- Verify history timeline integrity

---

## Phase 3: Persistence & API

### 3.1 Storage Layer

**Task 3.1.1: JSON Serialization**
```
Owner: Backend specialist
Dependencies: 1.2.x, 2.x
Status: Blocked
```
- Implement `Serialize`/`Deserialize` for all types
- Handle UUIDs, timestamps, optional fields
- Add `serde_json` derive macros throughout

**Task 3.1.2: Tarball Packaging**
```
Owner: Backend specialist
Dependencies: 3.1.1
Status: Blocked
```
- Implement `save_world()` - tarball creation
- Implement `load_world()` - tarball extraction
- Follow SPEC.md Section 5.1 directory structure
- Use `.wfw` extension

**Task 3.1.3: World Operations**
```
Owner: Backend specialist
Dependencies: 3.1.2
Status: Blocked
```
- `list_worlds()` - enumerate saved worlds (from tarball names)
- `delete_world()` - remove tarball
- `world_exists()` - check before overwrite
- Handle concurrent access (file locking)

---

### 3.2 HTTP API

**Task 3.2.1: Route Definitions**
```
Owner: API specialist
Dependencies: 3.1.3
Status: Blocked
```
- Define all routes per SPEC.md Section 7.1
- Use Axum router
- Add API versioning (/api/v1/)

**Task 3.2.2: World Generation Endpoint**
```
Owner: API specialist
Dependencies: 3.2.1, Phase 1 & 2 complete
Status: Blocked
```
- `POST /api/worlds` - create new world
- Accept generation config JSON
- Return world metadata (id, name)
- Kick off generation asynchronously

**Task 3.2.3: World Retrieval Endpoints**
```
Owner: API specialist
Dependencies: 3.2.1
Status: Blocked
```
- `GET /api/worlds` - list worlds
- `GET /api/worlds/:id` - world metadata
- `GET /api/worlds/:id/planet` - planet data
- `GET /api/worlds/:id/history` - history data
- `GET /api/worlds/:id/societies` - societies data
- `GET /api/worlds/:id/figures` - notable figures

**Task 3.2.4: Map Data Endpoint**
```
Owner: API specialist
Dependencies: 3.2.3
Status: Blocked
```
- `GET /api/worlds/:id/map` - render-ready map data
- Include polygon vertices, biome colors, resource locations
- Optimize for canvas rendering

**Task 3.2.5: Export Endpoint**
```
Owner: API specialist
Dependencies: 3.2.1
Status: Blocked
```
- `GET /api/worlds/:id/export` - download as .wfw tarball
- Set appropriate Content-Type header
- Stream for large worlds

**Task 3.2.6: Error Handling & Validation**
```
Owner: API specialist
Dependencies: 3.2.5
Status: Blocked
```
- Standard error response format
- 404 for missing worlds
- 400 for invalid config
- 500 for generation failures

---

### Phase 3 Verification

**Task 3.3.1: Phase 3 Integration Test**
```
Owner: Any agent
Dependencies: All 3.x tasks
Status: Blocked
```
- Generate a world via API
- Save and reload it
- Verify all endpoints return correct data
- Test error cases

---

## Phase 4: Visualization

### 4.1 HTML/Canvas Map View

**Task 4.1.1: Basic Canvas Setup**
```
Owner: Frontend specialist
Dependencies: 3.2.4
Status: Blocked
```
- Create `web/index.html` skeleton
- Set up canvas element with responsive sizing
- Implement basic rendering loop

**Task 4.1.2: Biome Color Mapping**
```
Owner: Frontend specialist
Dependencies: 4.1.1
Status: Blocked
```
- Define biome-to-color palette
- Fetch planet data from API
- Render polygons filled by biome type

**Task 4.1.3: Pan & Zoom Controls**
```
Owner: Frontend specialist
Dependencies: 4.1.2
Status: Blocked
```
- Implement mouse drag for panning
- Implement wheel for zoom
- Clamp zoom levels
- Smooth transitions

**Task 4.1.4: Overlay System**
```
Owner: Frontend specialist
Dependencies: 4.1.3
Status: Blocked
```
- Toggle overlays: resources, elevation heatmap, political boundaries
- Layer system with visibility toggles
- Legend display

**Task 4.1.5: Region Interaction**
```
Owner: Frontend specialist
Dependencies: 4.1.4
Status: Blocked
```
- Click polygon to select
- Show tooltip with region info
- Highlight selected region

---

### 4.2 History Timeline

**Task 4.2.1: Timeline Component**
```
Owner: Frontend specialist
Dependencies: 3.2.3
Status: Blocked
```
- Fetch events from API
- Render vertical timeline
- Show year markers
- Support scrolling for long histories

**Task 4.2.2: Event Filtering**
```
Owner: Frontend specialist
Dependencies: 4.2.1
Status: Blocked
```
- Filter by event type (checkboxes)
- Filter by society
- Filter by region
- Clear filters button

**Task 4.2.3: Event Details Panel**
```
Owner: Frontend specialist
Dependencies: 4.2.2
Status: Blocked
```
- Click event to expand
- Show full event description
- Link to related figures
- Link to affected regions

**Task 4.2.4: Figure Profiles**
```
Owner: Frontend specialist
Dependencies: 4.2.3
Status: Blocked
```
- Click figure to see profile
- Show biography, deeds timeline
- Show impact score
- List related events

---

### 4.3 Dashboard

**Task 4.3.1: World State Summary**
```
Owner: Frontend specialist
Dependencies: 3.2.3
Status: Blocked
```
- Current year display (large)
- Total population by species
- Number of active societies
- Resource summary statistics

**Task 4.3.2: Active Disasters Display**
```
Owner: Frontend specialist
Dependencies: 4.3.1
Status: Blocked
```
- List ongoing disasters
- Show affected regions
- Show estimated duration

**Task 4.3.3: Society/Faction List**
```
Owner: Frontend specialist
Dependencies: 4.3.2
Status: Blocked
```
- List all current societies
- Show territory size
- Show population
- Show relationships (ally/neutral/hostile indicators)

---

### Phase 4 Verification

**Task 4.4.1: Phase 4 Integration Test**
```
Owner: Any agent
Dependencies: All 4.x tasks
Status: Blocked
```
- Load visualization in browser
- Verify map renders correctly
- Verify timeline is scrollable
- Verify filtering works
- Check responsive layout

---

## Phase 5: Faction System (Future)

*Explicitly deferred. Tasks to be defined after Phase 2 is complete.*

---

## Task Status Board

| Phase | Task | Status | Dependencies |
|-------|------|--------|--------------|
| 1.1.1 | Initialize Rust Project | **Complete** | - |
| 1.1.2 | Configuration System | **Complete** | 1.1.1 |
| 1.1.3 | Storage Directory | **Complete** | 1.1.1 |
| 1.2.1 | Polygon & Mesh Types | **Complete** (issues) | 1.1.1 |
| 1.2.2 | Planet & Geography Types | **Complete** | 1.2.1 |
| 1.2.3 | Biome & Resource Types | **Complete** | 1.2.2 |
| 1.3.1 | Voronoi Generation | **In Progress** | 1.2.1 |
| 1.3.2 | Lloyd Relaxation | Blocked | 1.3.1 |
| 1.3.3 | Elevation Assignment | Blocked | 1.3.2 |
| 1.3.4 | Tectonic Simulation | Blocked | 1.3.3 |
| 1.3.5 | Erosion Simulation | Blocked | 1.3.4 |
| 1.4.1 | Ocean Detection | Blocked | 1.3.3 |
| 1.4.2 | River Generation | Blocked | 1.4.1 |
| 1.4.3 | Drainage Basins | Blocked | 1.4.2 |
| 1.5.1 | Climate Zones | Blocked | 1.3.3, 1.4.1 |
| 1.5.2 | Biome Assignment | Blocked | 1.5.1 |
| 1.6.1 | Resource Definitions | Blocked | 1.2.3, 1.5.2 |
| 1.6.2 | Resource Spawning | Blocked | 1.6.1 |
| 1.6.3 | Natural Wonders | Blocked | 1.6.2 |
| 1.7.1 | Phase 1 Integration | **In Progress** | All 1.x |
| 2.1.1 | Species Template Format | Pre-flight | 1.2.3 |
| ... | ... | ... | ... |

---

## Collaboration Guidelines

### For Contributing Agents

1. **Claim a task** by updating this file with your name in the "Owner" column
2. **Check dependencies** before starting - blocked tasks must wait
3. **Keep spec.md in sync** - if you find the spec needs adjustment, propose changes
4. **Write tests** for your implementation
5. **Update task status** when complete (Pre-flight -> In Progress -> Complete)
6. **Document edge cases** you discover in code comments

### Code Standards

- Run `cargo fmt` before committing
- Run `cargo clippy` and address warnings
- Add doc comments to public types and functions
- Keep modules focused - one concern per file
- Use error handling with `thiserror` or `anyhow`

### Communication

- Commit messages should reference task numbers (e.g., `[1.3.1] Add Voronoi generation`)
- Breaking changes should be discussed before implementation
- If a task is taking longer than 3 days, raise a flag

---

## Getting Started

1. Read `SPEC.md` for full context
2. Find an unclaimed task at the top of its dependency chain
3. Implement the task following the reference in SPEC.md
4. Write tests
5. Mark complete in this file
6. Move to next task
