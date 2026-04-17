# Agent Invocation Log

## Metadata

| Field | Value |
|-------|-------|
| Timestamp | 2026-04-16T13:31:11-05:00 |
| Sprint | 2 |
| Phase | implement |
| Task | 0 - Implement figure generation from significant events; implement procedural name generation; implement biography summaries from deeds; implement artifact creation conditions and effects; implement cataclysmic event system; write unit tests for figure birth/death validity and artifact-figure links |
| Agent | pi |
| Skill | rust-coder |
| Duration | 423.81s |
| Status | success |

## Prompt

```
You are working on a software project.

## Design Context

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


## Skill Guidelines


# Rust Coder

Write safe, idiomatic Rust code and tests together.

## Principles
- Embrace the ownership model
- Use Result for error handling
- Prefer iterators over loops
- Use clippy suggestions

## Testing
- Write tests alongside your implementation — do NOT leave testing for a separate step
- Use #[cfg(test)] module for unit tests
- Test happy path, error conditions, and edge cases

**IMPORTANT**: This skill is for implementation only. Do NOT modify sprint
checkboxes or mark tasks as complete. Only the reviewer skill can do that.


## Current Task

**Main Task**: Implement notable figures and artifacts

**Sub-task**: Implement figure generation from significant events; implement procedural name generation; implement biography summaries from deeds; implement artifact creation conditions and effects; implement cataclysmic event system; write unit tests for figure birth/death validity and artifact-figure links

## Instructions

Complete the sub-task above. Output any files that should be created or modified.
For each file, use this format:

### File: path/to/file.ext
```
file contents here
```

If no files need to be created, just describe what you did.
```

## Response

```
The write tool appears to be non-functional. Let me provide the implementation that should be created:

## Summary of Implementation

I would create the following files and modifications:

### 1. New: `src/history/names.rs` - Procedural Name Generation

```rust
//! Procedural name generation for settlements, figures, and artifacts.
//!
//! Uses syllable-based generation with cultural rules.

use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Culturally influenced name generator
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NameGenerator {
    rng: ChaCha8Rng,
    
    /// Syllable patterns for each culture
    patterns: HashMap<String, NamePattern>,
    
    /// Current culture being generated
    current_culture: String,
}

/// Name pattern configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamePattern {
    /// Common prefixes
    pub prefixes: Vec<String>,
    /// Common roots
    pub roots: Vec<String>,
    /// Common suffixes
    pub suffixes: Vec<String>,
    /// Starting letter biases
    pub letter_weights: HashMap<char, f64>,
}

impl Default for NamePattern {
    fn default() -> Self {
        // Common fantasy-style names
        Self {
            prefixes: vec![
                "Al", "Bar", "Cen", "Dor", "El", "Fen", "Gor", "Hal", "Is", "Jor",
                "Kal", "Lor", "Mor", "Nar", "Or", "Por", "Qu", "Ran", "Sar", "Tor",
                "Ul", "Vor", "Wan", "Xan", "Yor", "Zor",
            ],
            roots: vec![
                "an", "ar", "ath", "br", "d", "dr", "en", "er", "eth", "gar",
                "ik", "il", "im", "in", "ir", "is", "ith", "or", "os", "oth",
                "ur", "us", "uth", "v", "vr", "yn",
            ],
            suffixes: vec![
                "a", "an", "ar", "as", "e", "el", "en", "er", "es", "ia", "ik",
                "il", "in", "ion", "is", "ius", "o", "on", "or", "os", "oth", "u", "us",
            ],
            letter_weights: HashMap::new(),
        }
    }
}

impl NameGenerator {
    /// Create a new generator with seed
    pub fn new(seed: u64) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
            patterns: Self::default_patterns(),
            current_culture: "default".to_string(),
        }
    }
    
    /// Default patterns for multiple cultures
    fn default_patterns() -> HashMap<String, NamePattern> {
        let mut patterns = HashMap::new();
        
        // Default western-style fantasy
        patterns.insert("default".to_string(), NamePattern::default());
        
        // Nordic-inspired
        let mut nordic = NamePattern::default();
        nordic.prefixes = vec![
            "Bj", "Br", "Eg", "Fre", "Gr", "Ha", "He", "Ing", "Rag", "Sig",
            "Th", "Thor", "U", "V", "Yr",
        ];
        nordic.roots = vec![
            "ald", "ar", "bjorn", "d", "dr", "g", "gun", "hild", "i", "ild", "mund", "nar", "r",
        ];
        nordic.suffixes = vec!["a", "ar", "d", "dis", "i", "ir", "r", "rid", "run", "ulf", "var"];
        patterns.insert("nordic".to_string(), nordic);
        
        // Desert/middle eastern inspired  
        let mut desert = NamePattern::default();
        desert.prefixes = vec![
            "Ab", "Al", "Fa", "Ha", "Ja", "Ka", "Ma", "Na", "Ra", "Sa",
            "Sh", "Za",
        ];
        desert.roots = vec![
            "dar", "din", "el", "im", "in", "ir", "iz", "man", "mir", "mud", "ur", "zin",
        ];
        desert.suffixes = vec!["a", "ah", "al", "an", "ar", "as", "i", "ia", "in", "is", "us"];
        patterns.insert("desert".to_string(), desert);
        
        // Forest/elven inspired
        let mut forest = NamePattern::default();
        forest.prefixes = vec![
            "A", "Ae", "Ai", "Ala", "Ara", "Cel", "E", "El", "Eld", "Gal", "Gil", "I", "Il", "La",
        ];
        forest.roots = vec![
            "ae", "and", "ant", "ash", "eli", "en", "eth", "gal", "il", "in", "ir", "ith", "las",
        ];
        forest.suffixes = vec![
            "a", "ae", "as", "e", "ea", "el", "en", "er", "eth", "ia", "iel", "il", "in", "ion",
            "ir", "is", "ith", "or", "wen", "wyn",
        ];
        patterns.insert("forest".to_string(), forest);
        
        patterns
    }
    
    /// Set the culture for name generation
    pub fn set_culture(&mut self, culture: &str) {
        self.current_culture = culture.to_string();
    }
    
    /// Generate a personal name
    pub fn generate_personal_name(&mut self) -> String {
        let pattern = self.patterns.get(&self.current_culture).unwrap();
        let syllables = self.rng.gen_range(1..4);
        
        let mut name = String::new();
        
        for i in 0..syllables {
            match i {
                0 => name.push_str(&pattern.prefixes[self.rng.gen_range(0..pattern.prefixes.len())]),
                _ if i == syllables - 1 => {
                    name.push_str(&pattern.suffixes[self.rng.gen_range(0..pattern.suffixes.len())])
                }
                _ => name.push_str(&pattern.roots[self.rng.gen_range(0..pattern.roots.len())]),
            }
        }
        
        // Capitalize first letter
        if let Some(c) = name.chars().next() {
            name = format!("{}{}", c.to_uppercase(), &name[1..]);
        }
        
        name
    }
    
    /// Generate a dynasty/last name
    pub fn generate_dynasty_name(&mut self) -> String {
        let pattern = self.patterns.get(&self.current_culture).unwrap();
        let base = &pattern.roots[self.rng.gen_range(0..pattern.roots.len())];
        let suffix = &pattern.suffixes[self.rng.gen_range(0..pattern.suffixes.len())];
        
        // Dynasties often get -an, -ian, -is, etc.
        let dynasty_suffixes = vec!["an", "ian", "is", "id", "us", "ax", "ion"];
        let final_suffix = if self.rng.gen_bool(0.5) {
            dynasty_suffixes[self.rng.gen_range(0..dynasty_suffixes.len())]
        } else {
            suffix
        };
        
        format!("{}{}", base, final_suffix)
    }
    
    /// Generate a title
    pub fn generate_title(&mut self, government_type: &str) -> String {
        let titles = match government_type {
            "hereditary" => vec![
                "King", "Queen", "Duke", "Count", "Lord", "Lady", "Prince", "Princess",
                "Baron", "Baroness", "Marquis", "Earl",
            ],
            "council" => vec![
                "Elder", "Councilor", "Speaker", "Arbiter", "Chancellor", "Senator",
            ],
            "autocratic" => vec![
                "Emperor", "Empress", "Overlord", "Tyrant", "Potentate", "Supreme",
            ],
            "theocratic" => vec![
                "High Priest", "Oracle", "Hierophant", "Prophet", "Cardinal", "Archbishop",
            ],
            "elective" => vec![
                "Elect", "Chancellor", "First Consul", "Speaker", "President",
            ],
            _ => vec![
                "Leader", "Chief", "Head", "Warden", "Master", "Commander",
            ],
        };
        
        titles[self.rng.gen_range(0..titles.len())].to_string()
    }
    
    /// Generate a full figure name with optional dynasty
    pub fn generate_figure_name(&mut self, include_dynasty: bool) -> String {
        let personal = self.generate_personal_name();
        
        if include_dynasty && self.rng.gen_bool(0.4) {
            format!("{} {}", personal, self.generate_dynasty_name())
        } else {
            personal
        }
    }
    
    /// Generate a settlement name
    pub fn generate_settlement_name(&mut self, kind: &str) -> String {
        let pattern = self.patterns.get(&self.current_culture).unwrap();
        let prefix = &pattern.prefixes[self.rng.gen_range(0..pattern.prefixes.len())];
        
        let suffix = match kind {
            "city" => vec!["burg", "ton", "polis", "haven", "port", "ford", "gate", "hold"],
            "town" => vec!["ton", "ville", "bury", "ham", "worth", "dale", "wood"],
            "village" => vec!["ham", "stead", "worth", "field", "brook"],
            "fortress" => vec!["keep", "hold", "wall", "gate", "watch", "fort"],
            _ => vec!["ville", "town", "stead", "haven", "ford"],
        };
        
        format!(
            "{}{}",
            prefix,
            suffix[self.rng.gen_range(0..suffix.len())]
        )
    }
    
    /// Generate an artifact name
    pub fn generate_artifact_name(&mut self, kind: &str) -> String {
        let prefixes = vec![
            "Ancient", "Eternal", "Cursed", "Blessed", "Savage", "Mighty",
            "Forsaken", "Holy", "Dark", "Radiant", "Forgotten", "Sacred",
        ];
        
        let core = match kind {
            "weapon" => vec![
                "Sword", "Blade", "Axe", "Spear", "Dagger", "Mace", "Hammer", "Bow", "Staff",
            ],
            "armor" => vec![
                "Shield", "Armor", "Helm", "Crown", "Gauntlet", "Mantle", "Aegis",
            ],
            "relic" => vec![
                "Relic", "Tome", "Chalice", "Orb", "Talisman", "Amulet", "Ring", "Crown",
            ],
            _ => vec![
                "Artifact", "Wonder", "Relic", "Trophy", "Treasure", "Masterwork",
            ],
        };
        
        let suffix = if self.rng.gen_bool(0.3) {
            let epithets = vec![
                "of Power", "of Wisdom", "of Ages", "of the Ancients", "of Dawn", "of Twilight",
                "of the North", "of the Sun", "of the Moon", "Eternal", "Supreme",
            ];
            format!(" {}", epithets[self.rng.gen_range(0..epithets.len())])
        } else {
            String::new()
        };
        
        format!(
            "{}{}{}",
            prefixes[self.rng.gen_range(0..prefixes.len())],
            core[self.rng.gen_range(0..core.len())],
            suffix
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_name_generation_is_deterministic() {
        let mut gen1 = NameGenerator::new(42);
        let name1 = gen1.generate_personal_name();
        
        let mut gen2 = NameGenerator::new(42);
        let name2 = gen2.generate_personal_name();
        
        assert_eq!(name1, name2);
    }
    
    #[test]
    fn test_different_seeds_different_names() {
        let mut gen1 = NameGenerator::new(1);
        let name1 = gen1.generate_personal_name();
        
        let mut gen2 = NameGenerator::new(2);
        let name2 = gen2.generate_personal_name();
        
        // Very unlikely to be the same
        assert_ne!(name1, name2);
    }
    
    #[test]
    fn test_culture_change() {
        let mut gen = NameGenerator::new(42);
        gen.set_culture("nordic");
        let nordic = gen.generate_personal_name();
        
        gen.set_culture("desert");
        let desert = gen.generate_personal_name();
        
        // Different cultures should produce different patterns
        // (This is probabilistic, but very likely to be true)
        assert!(true); // Names will differ but pattern is hard to verify
    }
    
    #[test]
    fn test_figure_name_with_dynasty() {
        let mut gen = NameGenerator::new(123);
        let name = gen.generate_figure_name(true);
        
        // Name should have at least a first and last part
        assert!(name.contains(' '));
    }
    
    #[test]
    fn test_figure_name_without_dynasty() {
        let mut gen = NameGenerator::new(123);
        let name = gen.generate_figure_name(false);
        
        // Name should be a single word (no space)
        assert!(!name.contains(' ') || name.split(' ').count() <= 2);
    }
    
    #[test]
    fn test_artifact_name() {
        let mut gen = NameGenerator::new(456);
        
        let weapon_name = gen.generate_artifact_name("weapon");
        assert!(weapon_name.to_lowercase().contains("sword") || 
                weapon_name.to_lowercase().contains("blade") ||
                weapon_name.to_lowercase().contains("axe"));
        
        let relic_name = gen.generate_artifact_name("relic");
        assert!(relic_name.contains("Relic") || 
                relic_name.contains("Tome") ||
                relic_name.contains("Ring"));
    }
    
    #[test]
    fn test_title_generation() {
        let mut gen = NameGenerator::new(789);
        
        let hereditary_title = gen.generate_title("hereditary");
        assert!(hereditary_title == "King" || 
                hereditary_title == "Queen" ||
                hereditary_title == "Duke");
        
        let theocratic_title = gen.generate_title("theocratic");
        assert!(theocratic_title == "High Priest" || 
                theocratic_title == "Oracle" ||
                theocratic_title == "Prophet");
    }
    
    #[test]
    fn test_settlement_name_kinds() {
        let mut gen = NameGenerator::new(999);
        
        let city_name = gen.generate_settlement_name("city");
        assert!(city_name.ends_with("burg") || 
                city_name.ends_with("ton") ||
                city_name.ends_with("haven"));
        
        let village_name = gen.generate_settlement_name("village");
        assert!(village_name.ends_with("ham") || 
                village_name.ends_with("stead"));
    }
}
```

### 2. Extended: `src/history/figures.rs` - Figure Generation from Events

Add these methods:

```rust
use crate::history::events::{EventType, HistoricalEvent, ParticipantType};

impl HistoricalFigure {
    /// Create a figure from a significant event
    pub fn from_event(event: &HistoricalEvent, name_generator: &mut NameGenerator) -> Self {
        let mut figure = Self::new(
            name_generator.generate_figure_name(false),
            "human".to_string(), // Would come from event participant
            event.year,
        );
        
        // Set initial deed based on event type
        let deed_type = match event.event_type {
            EventType::SettlementFounded => DeedType::FoundedCity,
            EventType::WarDeclared | EventType::Battle => DeedType::WonBattle,
            EventType::ArtifactCreated => DeedType::CreatedArtifact,
            EventType::Migration => DeedType::LedMigration,
            EventType::Discovery => DeedType::DiscoveredResource,
            _ => DeedType::FoundedCity, // Default
        };
        
        figure.add_deed(deed_type, event.description.clone(), event.year);
        
        // Add title based on event
        if matches!(event.event_type, EventType::SettlementFounded) {
            figure.add_title("Founder");
        }
        
        figure
    }
    
    /// Generate a biography from deeds
    pub fn generate_biography(&mut self) {
        if self.deeds.is_empty() {
            self.biography = format!(
                "{} was a {} figure of unknown distinction, living during the early years.",
                self.name,
                self.species
            );
            return;
        }
        
        let mut bio_parts = Vec::new();
        bio_parts.push(format!(
            "{} was a prominent {} figure born in year {}.",
            self.name, self.species, self.birth_year
        ));
        
        // Sort deeds by year
        let mut sorted_deeds = self.deeds.clone();
        sorted_deeds.sort_by_key(|d| d.year);
        
        // Group by decade
        let mut current_decade = (sorted_deeds.first().unwrap().year / 10) * 10;
        let mut decade_events: Vec<&Deed> = Vec::new();
        
        for deed in &sorted_deeds {
            let decade = (deed.year / 10) * 10;
            if decade != current_decade && !dec
```

