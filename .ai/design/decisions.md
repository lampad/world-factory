# Architecture Decision Records

This document records key technical decisions made during the development of World Factory, including rationale, trade-offs considered, and alternatives evaluated.

---

## ADR-001: Rust as Primary Language

**Status:** Accepted  
**Date:** 2024-01

### Decision

World Factory is implemented primarily in Rust, using it for both the core generation engine and the HTTP API server.

### Rationale

1. **Performance:** Generation algorithms (Voronoi tessellation, erosion simulation, climate modeling) are CPU-intensive. Rust provides near-C performance with zero-cost abstractions, enabling sub-30-second generation for 64x64 worlds.

2. **Memory Safety:** Long-running server processes benefit from Rust's compile-time memory guarantees. No garbage collection pauses, predictable performance.

3. **Ecosystem Maturity:** Excellent support for required functionality:
   - `rand` / `rand_chacha`: Deterministic seeded RNG
   - `ndarray`: Multi-dimensional arrays for elevation grids
   - `noise`: Perlin/simplex noise for terrain variation
   - `axum`: Async web framework
   - `serde`: Serialization/deserialization

4. **Developer Experience:** Strong type system catches errors at compile time; `cargo` provides unified build, test, and dependency management.

### Trade-offs

- **Compile time:** Slower iteration cycle compared to interpreted languages (Python, JS). Mitigation: incremental compilation, efficient CI caching.
- **Learning curve:** Steeper for developers unfamiliar with Rust's ownership model. Mitigation: clear module boundaries, documented patterns.
- **Build complexity:** More complex build configuration. Mitigation: Standard Cargo workspace setup.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **Python** | Insufficient performance for real-time generation; would require C extensions or GPUs for acceptable speeds |
| **Go** | Better GC than Java, but still lacks Rust's performance guarantees; ecosystem less mature for procedural generation |
| **C++** | Similar performance but no memory safety guarantees; significantly more verbose; longer compile times |
| **JavaScript/WASM** | Browser visualization is JS, but WASM compilation for core algorithms adds complexity without clear benefit for server-side rendering |

### Consequences

- All core generation logic lives in `src/world/generation/` and `src/history/`
- HTTP API in `src/api/` wraps library functions
- Binary crate (`src/main.rs`) orchestrates startup

---

## ADR-002: Axum for HTTP API Server

**Status:** Accepted  
**Date:** 2024-01

### Decision

Use Axum as the HTTP framework, built on Tokio and Tower.

### Rationale

1. **Async-First:** Built on Tokio for non-blocking I/O, essential for a server handling multiple concurrent requests (world listing, loading, generation).

2. **Type-Safe Routing:** Declarative route definitions with compile-time extraction of path parameters, query strings, and request bodies. Reduces runtime errors.

3. **Lightweight:** Minimal framework overhead compared to Actix-web. Focuses on the essentials without feature bloat.

4. **Ecosystem Integration:** Works seamlessly with Tower middleware (CORS, rate limiting, logging) and serde for JSON handling.

5. **Axum Design Philosophy:** Follows idiomatic Rust patterns—traits, generics, and composition—aligning with the project's overall architecture.

### Trade-offs

- **Feature Parity:** Less mature than Actix-web for advanced features ( websockets, etc.). Mitigation: Phase 1-4 don't require advanced features; Phase 5 can extend.
- **Documentation:** Axum docs are good but less extensive than Actix. Mitigation: Actix was considered and rejected for being "too magical."

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **Actix-web** | More feature-rich but perceived as "too much magic"; configuration often opaque; compile times longer |
| **Rocket** | Requires nightly Rust for derivations; opinionated about async; less active development |
| **Warp** | Excellent type safety but more verbose; less ergonomic for simple CRUD endpoints |
| **Standard HTTP (tiny_http)** | Too low-level; would require significant boilerplate for routing and state management |

---

## ADR-003: Voronoi-Based World Representation

**Status:** Accepted  
**Date:** 2024-01

### Decision

The world is represented as a mesh of Voronoi polygons, generated from quasirandom seed points with Lloyd relaxation.

### Rationale

1. **Gameplay Constraints:** Unlike pure noise (Perlin, Simplex) which produces continuous gradients, Voronoi creates discrete regions—the fundamental unit for:
   - Biome assignment (each polygon gets one biome)
   - Resource distribution (per-polygon deposits)
   - Political boundaries (society territory = set of polygons)
   - River generation (follow polygon edges and centers)

2. **Graph Structure:** Polygons form a natural adjacency graph, enabling:
   - BFS flood-fill for ocean detection
   - Gradient descent for river paths
   - Neighbor-based biome coherence
   - Territory expansion algorithms

3. **Visual Clarity:** Irregular polygon shapes are more visually interesting than grid cells, easier to identify regions.

4. **Established Approach:** Amit Patel's polygon map generation provides solid theoretical foundation and implementation guidance.

### Trade-offs

- **Edge Cases:** Voronoi cells at boundaries can be degenerate (very few vertices). Mitigation: Clip to world bounds, filter degenerate polygons, use Lloyd relaxation to improve distribution.
- **Computational Complexity:** Fortune's algorithm is O(n log n); acceptable for n ≤ 4096 polygons.
- **Regularity:** Even with quasirandom seeds and Lloyd relaxation, polygon sizes vary. Acceptable for gameplay; can be tuned.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **Regular Grid (64x64)** | Too regular, visually uninteresting; poor fit for geographic boundaries; would require subdivision anyway |
| **Hex Grid** | Better adjacency properties than squares but still too regular; less intuitive for some algorithms |
| **Pure Noise Fields** | Good for continuous values (elevation, temperature) but poor for discrete regions; would need additional segmentation step |
| **Delaunay Triangulation only** | Triangles are awkward for region representation; Voronoi dual provides cleaner polygons |

---

## ADR-004: R2 Quasirandom Seed Distribution

**Status:** Accepted  
**Date:** 2024-01

### Decision

Use the R2 low-discrepancy sequence (based on golden ratio) for initial seed point placement: `x = (i × 0.618...) % 1.0`, `y = (i × 0.366...) % 1.0`.

### Rationale

1. **Uniform Coverage:** Quasirandom sequences provide better uniformity than pseudorandom for spatial distribution, reducing clustering and voids.

2. **Reproducibility:** Deterministic given a seed—same seed always produces same point distribution, enabling reproducible world generation.

3. **Simplicity:** Pure mathematical formula; no lookup tables or complex initialization.

4. **Golden Ratio Properties:** Using irrational numbers ensures points never align or form regular patterns.

### Trade-offs

- **Visible Patterns:** Quasirandom sequences can produce subtle visible patterns at certain resolutions. Lloyd relaxation mitigates this.
- **Not Blue Noise:** R2 has different spectral properties than blue noise. For world generation purposes, this is acceptable.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **Pure Random (rand)** | Clustering and voids cause uneven polygon sizes; Lloyd relaxation helps but doesn't fully compensate |
| **Poisson Disk Sampling** | Better spacing but more complex; requires iterative rejection; slower for large n |
| **Regular Grid with Jitter** | Too regular; patterns visible even with jitter |
| **Halton Sequence** | Similar properties to R2 but R2 is simpler to implement with golden ratio |

---

## ADR-005: Lloyd Relaxation for Polygon Uniformity

**Status:** Accepted  
**Date:** 2024-01

### Decision

Apply 1-2 iterations of Lloyd's algorithm after initial Voronoi generation, computing polygon centroids and repositioning seeds.

### Rationale

1. **Uniform Polygon Sizes:** Lloyd relaxation produces more evenly-sized polygons, improving visual consistency and gameplay balance.

2. **Preserves Topology:** Unlike other relaxation methods, Lloyd maintains proper Voronoi adjacency relationships.

3. **Configurable:** Exposing iteration count in `WorldConfig.lloyd_iterations` allows tuning between speed (fewer iterations) and quality (more iterations).

4. **Jitter Factor:** Adding random perturbation (0.2 factor) prevents points from collapsing to perfect grid during relaxation.

### Trade-offs

- **Computational Cost:** Each iteration requires recalculating Voronoi diagram. 2 iterations doubles Voronoi computation time. Acceptable given generation speed is dominated by other factors.
- **Over-Relaxation:** Too many iterations can cause oscillation or grid-like patterns. Hard limit of 5 iterations enforced.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **No Relaxation** | Acceptable but produces more varied polygon sizes; kept quasirandom as fallback |
| **Weighted Centroid Relaxation** | More complex; centroid weights based on area can help irregular polygons but adds complexity |
| **Centroidal Voronoi Tessellation (CVT)** | Full CVT converges to perfect uniform cells but requires many iterations; overkill for this use case |

---

## ADR-006: Tarball + JSON Persistence Format

**Status:** Accepted  
**Date:** 2024-01

### Decision

Worlds are persisted as gzip-compressed tar archives (`.wfw` extension) containing JSON files organized by domain.

### Rationale

1. **Simplicity:** No database dependency; worlds are portable files that can be backed up, shared, or transferred easily.

2. **Human-Readable:** JSON files are inspectable and debuggable. A corrupted world can be partially recovered.

3. **Structured Organization:** Separate files for different concerns (world metadata, planet data, history) enable:
   - Partial loading (load metadata without full planet)
   - Selective updates (only rewrite changed files)
   - Easy inspection (view events.json separately)

4. **Compression:** Gzip compression (via flate2) reduces storage footprint significantly for JSON text.

5. **Standard Format:** TAR + GZIP is universally supported; no custom binary format to maintain.

### Trade-offs

- **Performance:** Tarball extraction on load is slower than reading from a database. Mitigation: worlds are typically small (< 1 MB); load times acceptable.
- **Atomicity:** Saving involves creating a tarball, then renaming. If interrupted, partial files could exist. Mitigation: write to temp file, then atomic rename.
- **Concurrent Access:** No file locking; concurrent writes to same world could corrupt. Mitigation: rare in practice; OS handles read sharing.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **SQLite** | Adds dependency; harder to inspect; better for high-frequency writes, not our use case |
| **PostgreSQL/MySQL** | Overkill; requires server setup; worlds are self-contained units |
| **Single JSON File** | Less structured; hard to partial-load; larger file sizes |
| **MessagePack/CBOR Binary** | Not human-readable; harder to debug; marginal performance gain |

### File Structure

```
{uuid}.wfw/
├── world.json          # Top-level metadata and full world state
├── planet/
│   ├── geography.json  # Mesh, elevation, hydrology (loaded on demand)
│   ├── biomes.json     # Biome assignments
│   └── resources.json  # Resource deposits
├── history/
│   ├── events.json     # All historical events
│   └── figures.json    # Notable figures
└── time/
    └── state.json      # Current simulation year
```

---

## ADR-007: Graph-Based Elevation Assignment

**Status:** Accepted  
**Date:** 2024-01

### Decision

Elevation is assigned using graph-based propagation from coastlines, not raw noise values.

### Rationale

1. **Constraint Satisfaction:** This approach guarantees:
   - Coastal polygons = elevation 0
   - Mountains at maximum distance from coast
   - Monotonic elevation paths (no local minima except intended lakes)

2. **Geographic Coherence:** Rivers flow logically downhill; elevation changes smoothly across terrain.

3. **Tectonic Integration:** Plate boundaries can be marked for mountain building; elevation respects geological features.

4. **Performance:** BFS from coastlines is O(n) where n = number of polygons.

### Trade-offs

- **Less "Natural" Variation:** Pure noise produces more organic-looking terrain. Mitigation: combine with noise-based variation for micro-features.
- **Requires Ocean Detection:** Must identify ocean polygons first (via flood-fill from boundaries). Sequential dependency.
- **Plateau Effects:** Can create unnaturally flat interiors. Mitigation: noise perturbation added to final elevation.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **Pure Perlin Noise** | Produces gradient-based elevation but no constraints; coastlines would be arbitrary elevation isolines |
| **Diamond-Square** | Grid-based; doesn't fit Voronoi structure |
| **Multi-Octave Noise (FBM)** | Better micro-detail but still unconstrained; would need post-processing for coastline elevation |

---

## ADR-008: HashMap-Based Entity Storage

**Status:** Accepted  
**Date:** 2024-01

### Decision

Entities (polygons, resources, biomes) are stored in HashMap collections keyed by polygon ID (u32).

### Rationale

1. **O(1) Lookup:** Given a polygon ID, retrieval is constant time regardless of mesh size. Critical for algorithms traversing neighbors.

2. **Sparse Storage:** Not all polygons have resources or special features; HashMap naturally represents this without allocating for empty values.

3. **Serialization:** serde handles HashMap serialization efficiently; JSON representation is intuitive.

4. **Mutation Safety:** Rust's borrow checker prevents concurrent modification; HashMap operations are safe.

### Trade-offs

- **Iteration Order:** HashMap iteration order is not guaranteed; undeterministic for save/load roundtrips. Mitigation: sort when serializing if order matters (events by year).
- **Memory Overhead:** HashMap has overhead per entry. Acceptable given typical world has < 5000 polygons.
- **No Spatial Index:** HashMap doesn't exploit polygon geometry. Mitigation: PolygonMesh provides spatial queries; use for point-in-polygon, neighbor lookup.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **Vec indexed by ID** | Assumes contiguous IDs (0..n); easier but doesn't support ID remapping |
| **BTreeMap** | Sorted iteration useful but unnecessary; O(log n) lookup slightly slower |
| **Dedicated Graph Structure** | Overkill; HashMap + PolygonMesh neighbor list is sufficient |

---

## ADR-009: Species-Agnostic Core Architecture

**Status:** Accepted  
**Date:** 2024-01

### Decision

World generation is species-agnostic; the core engine doesn't depend on specific species definitions. Species are injected as configuration.

### Rationale

1. **Extensibility:** Users can define custom species (elves, dwarves, aliens) without modifying core generation code.

2. **Separation of Concerns:** World geometry (continents, rivers, biomes) exists independently of who inhabits it.

3. **Reusability:** Same planet can be "repopulated" with different species scenarios.

4. **Configuration-Driven:** Species loaded from YAML/JSON templates; validates on load.

### Trade-offs

- **Interface Complexity:** Species-agnostic code requires abstract interfaces (traits). More boilerplate but cleaner architecture.
- **Behavior Generalization:** Algorithms must work for any species combination. Some optimizations specific to "typical" species aren't possible.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **Hardcoded Human Species** | Simpler initially but limits extensibility; would require refactoring for Phase 5 |
| **Database-Backed Species** | Overkill; YAML/JSON templates are sufficient for expected scale |

---

## ADR-010: Synchronous Generation with Async Wrapper

**Status:** Accepted  
**Date:** 2024-01

### Decision

World generation runs synchronously by default, with async spawning available for large worlds (> 32x32).

### Rationale

1. **Simplicity:** Synchronous code is easier to reason about, debug, and test. No async/await complexity in generation algorithms.

2. **Sufficient Performance:** Most worlds (32x32, 64x64) generate in under 30 seconds synchronously. Blocking a tokio thread is acceptable.

3. **Async for I/O:** HTTP handlers and file I/O are async; generation itself doesn't require parallelism.

4. **Scalability Strategy:** If larger worlds are needed, use `tokio::task::spawn_blocking` to run synchronous generation in a background task.

### Trade-offs

- **Request Blocking:** Large world generation blocks the async runtime. Mitigation: async spawning for worlds > 32x32; return 202 Accepted with polling.
- **No Parallelism Within Generation:** Can't use multiple cores for generation. Mitigation: single-threaded performance is sufficient for target use case.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **Fully Async Generation** | Complex; requires Send + Sync bounds on RNG; rayon parallelism adds complexity without clear benefit |
| **Rayon Parallelism** | Good for embarrassingly parallel tasks but generation is sequential (each step depends on previous) |
| **Thread Pool** | More infrastructure; async spawning is simpler |

---

## ADR-011: Seeded Deterministic RNG

**Status:** Accepted  
**Date:** 2024-01

### Decision

All random operations use a seeded ChaCha8 RNG (`rand_chacha::ChaCha8Rng`), initialized from `WorldConfig.seed`.

### Rationale

1. **Reproducibility:** Same seed + same config = identical world. Essential for:
   - Bug reproduction
   - Sharing worlds between users
   - Deterministic CI/CD

2. **Statistical Quality:** ChaCha8 is a cryptographically-derived stream cipher; excellent statistical properties for procedural generation.

3. **Seeded Initialization:** Single seed value seeds the entire RNG chain; all random operations derive from this.

### Trade-offs

- **State Management:** RNG state must be threaded through all generation functions. Mitigation: pass mutable reference; clear API boundaries.
- **Fork Handling:** If generation is parallelized, each thread needs its own RNG state derived deterministically from seed.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **Global RNG** | Thread-unsafe; order of operations becomes unpredictable across modules |
| **StdRNG (OsRng)** | Not seeded; cannot reproduce results |
| **Xorshift** | Faster but poorer statistical properties; ChaCha8 is fast enough |

---

## ADR-012: Biome Matrix Assignment

**Status:** Accepted  
**Date:** 2024-01

### Decision

Biomes are assigned via temperature × precipitation matrix lookup, with elevation adjustments for alpine/mountain biomes.

### Rationale

1. **Scientific Basis:** Temperature and precipitation are the primary drivers of biome distribution in real-world ecology. This approach mirrors established climate classification systems (Köppen).

2. **Deterministic:** Same temperature + moisture values always produce same biome. No hidden randomness.

3. **Simple Implementation:** Matrix lookup is O(1); elevation override is a simple threshold check.

4. **Elevation Flexibility:** Alpine/mountain biomes override temperature/moisture rules, correctly representing high-altitude environments.

### Trade-offs

- **Simplified Model:** Real-world biome distribution is more complex. Mitigation: matrix produces acceptable results for game worlds.
- **Discrete Boundaries:** Transitions between biomes are abrupt. Real ecosystems have gradual ecotones. Acceptable for discrete polygon representation.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **ML-Based Classification** | Overkill; requires training data; not interpretable |
| **Rule-Based Expert System** | Similar complexity but harder to tune |
| **Lookup Table with Interpolation** | More nuanced but marginal improvement |

---

## ADR-013: Error Handling with anyhow + thiserror

**Status:** Accepted  
**Date:** 2024-01

### Decision

Use `anyhow::Result<T>` for fallible operations in application logic and `thiserror` for typed errors at API boundaries.

### Rationale

1. **Contextual Errors:** `anyhow::Context` enables chaining error context ("failed to generate rivers: failed to detect oceans").

2. **API Contracts:** `thiserror` creates structured error types for public API boundaries (StorageError, GenerationError).

3. **Ergonomic:** Both crate minimize boilerplate with derive macros.

4. **Ecosystem Standard:** Both are widely used in Rust; idiomatic error handling.

### Trade-offs

- **No Error Codes:** Both produce String-based errors. Mitigation: structured error enums with variants; `thiserror` variant introspection.
- **Runtime Overhead:** String formatting has cost. Acceptable for error paths.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **Manual Error Enums** | Verbose; requires writing Display impls manually |
| **failure crate** | Deprecated; anyhow succeeded it |
| **Box<dyn Error>** | Too dynamic; loses type information |

---

## ADR-014: Vanilla HTML/Canvas Visualization

**Status:** Accepted  
**Date:** 2024-01

### Decision

Visualization is implemented as a static HTML + Canvas SPA with vanilla JavaScript, served alongside the API.

### Rationale

1. **Zero Build Dependencies:** No npm, webpack, or bundler required. Simplifies deployment.

2. **Direct Canvas Access:** Low-level pixel manipulation for map rendering; no abstraction overhead.

3. **Sufficient for Read-Only:** Phase 1-4 visualization is read-only; no complex interactivity required.

4. **Portable:** Single `web/` directory; can be hosted anywhere (S3, nginx, embedded).

5. **Extensible:** Can add D3.js, Mapbox, or React later if interactivity needs grow.

### Trade-offs

- **Code Organization:** Vanilla JS can become messy for larger SPAs. Mitigation: clear module structure in `web/js/`.
- **No Type Safety:** JS lacks TypeScript's compile-time checking. Acceptable for this scale.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **React/Vue SPA** | Adds build complexity; overkill for read-only visualization |
| **WebGL** | Lower-level; Canvas 2D sufficient for polygon rendering |
| **Server-Side Rendering** | Doesn't fit interactive visualization requirements |

---

## ADR-015: Module Structure: Separation of Core, History, and API

**Status:** Accepted  
**Date:** 2024-01

### Decision

Source code is organized into three main hierarchies:
- `src/world/` - Core world generation (geography, biomes, resources)
- `src/history/` - Historical simulation (beings, societies, events)
- `src/api/` - HTTP layer (handlers, routes, state)

### Rationale

1. **Clear Ownership:** Each module has a single responsibility; reduces coupling.

2. **Independent Evolution:** History simulation can be enhanced without touching world generation.

3. **Testing:** Each module can be unit tested in isolation.

4. **Build Optimization:** Cargo can compile modules in parallel; incremental compilation helps.

### Trade-offs

- **Cross-Cutting Concerns:** Some types (Polygon, Biome) are used across modules. Shared via `crate::world::entities` re-exports.
- **Import Complexity:** Deep module paths (`crate::world::generation::voronoi`). Mitigation: use glob re-exports at module boundaries.

### Alternatives Considered

| Alternative | Why Rejected |
|-------------|--------------|
| **Flat Structure** | All files in `src/`; becomes unwieldy as codebase grows |
| **Feature Flags** | Conditional compilation adds complexity; modules are cleaner |
| **Crate per Module** | Workspace complexity; overkill for this project size |

---

## ADR-016: Platform-Specific Data Directories

**Status:** Accepted  
**Date:** 2024-01

### Decision

Storage directory location is platform-aware, following OS conventions:
- macOS: `~/Library/Application Support/world-factory/worlds/`
- Linux: `~/.local/share/world-factory/worlds/` (or `$XDG_DATA_HOME`)
- Windows: `%LOCALAPPDATA%\world-factory\worlds\`

### Rationale

1. **User Expectations:** Users expect applications to follow platform conventions for data storage.

2. **Permissions:** Platform-specific directories have appropriate permissions; avoids cluttering home directory.

3. **Environment Override:** `WORLD_FACTORY_DIR` env var allows explicit override for development/testing.

### Trade-offs

- **Cross-Platform Testing:** Tests must account for platform differences. Mitigation: use `tempfile` crate for tests.
- **Directory Creation:** Must ensure directories exist on first run. Mitigation: `fs::create_dir_all`.

---

## Summary of Key Trade-offs

| Decision | Primary Benefit | Primary Cost |
|----------|-----------------|--------------|
| Rust | Performance, safety | Compile time, learning curve |
| Axum | Async, type-safe | Less mature than Actix |
| Voronoi | Discrete regions, graph structure | Edge case handling |
| R2 Quasirandom | Uniform coverage | Subtle patterns |
| Tarball + JSON | Simplicity, portability | Load performance |
| ChaCha8 RNG | Reproducibility, quality | State threading |
| Async/Blocking Gen | Simplicity | Large world blocking |
| Vanilla JS SPA | Zero build deps | Code organization |

---

## Rejected Patterns

The following patterns were considered and rejected:

### No Global State
Rejected: Using `lazy_static` or `once_cell` for global RNG or config.

Rationale: Harder to test; non-deterministic behavior leaks into unexpected places.

### No Builder Pattern for Entities
Rejected: `Planet::builder().name("Earth").radius(6371).build()`

Rationale: Entities are data structures, not complex objects. Simple constructors sufficient.

### No Repository Pattern
Rejected: `WorldRepository`, `PlanetRepository` trait objects.

Rationale: Only one storage implementation (tarball). Abstraction overhead unjustified until multiple backends exist.

### No Event Sourcing
Rejected: Storing all events and replaying for current state.

Rationale: Current year is sufficient for Phase 1-4. Event sourcing adds complexity for marginal benefit.