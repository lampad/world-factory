# World Factory - Procedural World & History Generation System

## 1. Overview

**Project Name:** World Factory  
**Type:** Headless procedural world generation server with HTML/Canvas visualization layer  
**Core Functionality:** Generate configurable earthlike planets with geological, climatic, and ecological systems; simulate pre-history with configurable time depth; track historical events and notable figures; support configurable "being" species with templated behaviors.  
**Target Users:** Game designers, worldbuilders, TTRPG campaign designers, procedural generation enthusiasts

---

## 2. Architecture

### 2.1 High-Level Components

```
┌─────────────────────────────────────────────────────────────┐
│                      World Factory                          │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │ World Gen   │  │ History     │  │ Faction System      │ │
│  │ Engine      │  │ Simulator   │  │ (Phase 2)           │ │
│  │ (Rust)      │  │ (Rust)      │  │                     │ │
│  └──────┬──────┘  └──────┬──────┘  └──────────┬──────────┘ │
│         │                │                     │            │
│  ┌──────┴────────────────┴─────────────────────┴──────────┐ │
│  │              Persistence Layer (tarball/JSON)           │ │
│  └─────────────────────────────────────────────────────────┘ │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │              HTTP API Server (Rust)                     │ │
│  └─────────────────────────────────────────────────────────┘ │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │              HTML/Canvas Visualization                  │ │
│  └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

### 2.2 Tech Stack

- **Core Engine:** Rust (performance, memory safety, excellent for complex simulation)
- **Persistence:** File-based (tarball containing JSON documents)
- **API:** HTTP server (Rust, e.g., Axum or Actix-web)
- **Visualization:** Static HTML/Canvas - single-page application served alongside the API

### 2.3 Data Model Overview

```
World
├── Planet
│   ├── Geography (elevation, tectonic plates, landmasses)
│   ├── Hydrology (oceans, rivers, lakes, groundwater)
│   ├── Atmosphere (weather systems, climate zones)
│   ├── Biomes (temperature, precipitation, flora, fauna)
│   ├── Resources (minerals, materials, organic)
│   └── TimeState (current year, time scale)
├── Beings (species templates with configurable behaviors)
├── Societies (factions, cultures, religions)
├── History (events, figures, artifacts)
└── CurrentState (active factions, settlements, conflicts)
```

---

## 3. World Generation Pipeline

### Phase A: Geography (Voronoi + Noise Hybrid)

Based on Amit Patel's polygonal map generation approach.

**A.1 Polygon Generation**
- Generate N random seed points using quasirandom/dithered distribution (blue noise approximation)
- Apply Lloyd relaxation (1-2 iterations) for even distribution
- Generate Voronoi diagram from seed points
- Result: irregular polygon mesh representing regions

**A.2 Elevation & Tectonics**
- Assign elevation values using domain constraints (not raw noise):
  - Coastal tiles = elevation 0
  - Mountains = highest elevation, positioned farthest from coastline
  - Use graph-based approach where elevation follows gameplay constraints
- Simulate basic plate tectonics:
  - Group adjacent polygons into tectonic plates
  - Define plate boundaries (divergent, convergent, transform)
  - Calculate crustal movement effects on elevation
- Apply erosion simulation (fluvial, thermal) over configurable time steps

**A.3 Hydrology**
- Identify ocean regions (lowest elevation connected to map edges)
- Generate rivers: paths from mountains to coast using gradient descent
- Calculate drainage basins per polygon
- Groundwater stores based on precipitation and rock permeability

**A.4 Atmosphere & Weather (Simplified)**
- Define climate zones based on latitude and elevation
- Prevailing wind patterns
- Precipitation shadows (mountains block moisture)
- Temperature gradients

**A.5 Biome Assignment**
- Use temperature + precipitation matrix to assign biomes:
  - Tropical rainforest, tropical savanna, desert, grassland
  - Temperate forest, temperate rainforest, taiga, tundra
  - Arctic, alpine, freshwater, saltwater
- Ensure biome transitions are geographically coherent

### Phase B: Resources

Resources spawn based on biome type, geology, and time.

**B.1 Resource Categories**
| Category | Examples | Biome Affinity |
|----------|----------|-----------------|
| Minerals | Iron, copper, gold, gems | Mountains, hills (high precedence) |
| Energy | Coal, oil, natural gas | Swamps, coastal deposits |
| Materials | Stone, clay, timber | Forests, taiga |
| Organic | Fish, game, fertile soil | Rivers, plains, coastal |
| Water | Freshwater sources | Universal but varies by climate |

**B.2 Spawning Rules**
- Each polygon has a "resource potential" based on its geology
- Apply probability distributions for each resource type
- Time affects accumulation (older regions = more resources)
- Rare resources (gems, oil) have lower spawn probability

### Phase C: Time & Natural Events

**C.1 Time Model**
- Time unit: Year (configurable)
- Time scale is configurable per simulation
- Events can happen at sub-year granularity but world state updates yearly

**C.2 Natural Disasters**
| Disaster | Effect | Frequency |
|----------|--------|-----------|
| Flood | Alters river paths, terrain | Common in wet regions |
| Earthquake | Shifts elevation, creates mountains | Tectonic boundaries |
| Volcano | Creates new land, deposits minerals | Volcanic regions |
| Drought | Reduces water, desertification | Arid regions |
| Wildfire | Clears forests | Dry forested regions |
| Meteor impact | Major terrain alteration | Rare |

### Phase D: Natural Wonders

Special landmarks generated based on unique geographic combinations:
- Grand canyon, Niagara falls, Mount Everest analogs
- Great barrier reef, vast cave systems
- Sacred groves, ancient forests

---

## 4. History Generation

### 4.1 Pre-History Generation

Generate configurable years of history before "present day":

**D.1 Being/Species Templates**
```yaml
species_template:
  name: "Human"
  base_traits:
    - name: "Curious"
      effect: "+10% discovery rate"
    - name: "Territorial"
      effect: "Built-in border defense"
  behaviors:
    expansion: 0.7  # tendency to expand territory
    cooperation: 0.5  # tendency to form alliances
    resource_gathering: 0.8
  societies:
    - type: "Tribe"
    - type: "Chiefdom"
    - type: "Nation"
```

Users can define custom species via configuration.

**D.2 Civilization Emergence**
- Beings spawn in suitable biomes (not deserts, tundra, ocean)
- Population grows over time based on resources
- Beings form groups: families -> bands -> tribes -> chiefdoms -> nations

**D.3 Historical Events**
Events are generated probabilistically based on world state:

| Event Type | Effects | Triggers |
|------------|---------|----------|
| Settlement Founded | New city, population | Suitable location |
| War Declared | Conflict between societies | Border tension, resources |
| Migration | Population movement | Overpopulation, disaster |
| Plague | Population reduction | Dense settlements |
| Discovery | Technology advance, resources | Proximity to features |
| Cultural Shift | Trait changes | Random or triggered |
| Artifact Creation | Powerful item created | Rare, special conditions |
| Artifact Activation | World-altering effect | Cataclysmic, very rare |

**D.4 Notable Figures**
Each significant event generates a historical figure:
```json
{
  "id": "uuid",
  "name": "Thorin Ironforge",
  "species": "human",
  "birth_year": -450,
  "death_year": -380,
  "titles": ["King", "Conqueror", "Smith"],
  "deeds": [
    {"type": "founded_city", "name": "Ironhold", "year": -420},
    {"type": "won_battle", "name": "Battle of Red Mesa", "year": -400},
    {"type": "discovered_artifact", "name": "Crown of Ages", "year": -390}
  ],
  "impact_score": 85
}
```

**D.5 Historical Artifacts**
Artifacts are rare items with world-altering potential:
- Creation requires specific conditions (rare resources + notable figure + time)
- Activation effects: terrain destruction, population devastation, technology leaps
- History log records all artifact activities
- Cataclysmic events are very rare (probability < 0.1% per year per artifact)

---

## 5. Persistence

### 5.1 Storage Format

Worlds stored as tarball archives (.wfw extension):

```
my_world.wfw/
├── world.json          # Top-level world metadata
├── planet/
│   ├── geography.json  # Polygon mesh, elevation, hydrology
│   ├── biomes.json     # Biome assignments per polygon
│   ├── resources.json  # Resource locations and quantities
│   └── weather.json    # Climate and weather patterns
├── history/
│   ├── events.json     # All historical events chronologically
│   ├── figures.json    # Notable people
│   └── artifacts.json  # Historical artifacts
├── societies/
│   ├── factions.json   # Current factions/societies
│   └── settlements.json # Cities, towns, villages
└── time/
    └── state.json      # Current year, time scale, active disasters
```

### 5.2 World Metadata
```json
{
  "id": "uuid",
  "name": "Middle Earth Clone",
  "created_at": "2024-01-15T10:30:00Z",
  "config": {
    "width": 64,
    "height": 64,
    "pre_history_years": 500,
    "time_scale": "years",
    "seed": 12345
  },
  "current_year": 1247,
  "planet_type": "earthlike"
}
```

### 5.3 Operations
- **Save:** Pack world state into tarball
- **Load:** Unpack tarball into memory
- **List:** Show all saved worlds in storage directory
- **Delete:** Remove world tarball

---

## 6. Visualization (HTML/Canvas)

### 6.1 View Modes

**Map View**
- Canvas rendering of world map
- Color-coded by biome type
- Overlay options: resources, political boundaries, terrain elevation
- Zoom: fit to window, region zoom, tile zoom
- Pan via drag

**History Timeline**
- Vertical timeline of events
- Filter by: event type, society, figure, region
- Click event to see details
- Click figure to see biography

**Faction View**
- List of current societies/factions
- Each faction shows: territory, resources, relationships
- Simple relationship graph (ally/neutral/hostile)

**World State Dashboard**
- Current year display
- Active disasters count
- Population totals by species
- Resource summary

### 6.2 Interaction
- Read-only viewing
- Click regions to see details
- Hover for tooltips
- Export current view as PNG (stretch goal)

---

## 7. API Design

### 7.1 Endpoints

```
POST   /api/worlds                    # Generate new world
GET    /api/worlds                    # List all worlds
GET    /api/worlds/:id               # Get world metadata
GET    /api/worlds/:id/planet         # Get planet data
GET    /api/worlds/:id/history       # Get history
GET    /api/worlds/:id/history/events # Get events (paginated)
GET    /api/worlds/:id/societies      # Get societies/factions
GET    /api/worlds/:id/figures        # Get notable figures
DELETE /api/worlds/:id               # Delete world
GET    /api/worlds/:id/export        # Download as tarball

POST   /api/worlds/:id/simulate       # Advance time (Phase 2)
GET    /api/worlds/:id/map           # Get map render data

GET    /visual/*                     # Serve HTML/Canvas visualization
```

### 7.2 World Generation Request

```json
POST /api/worlds
{
  "name": "My Fantasy World",
  "config": {
    "width": 64,
    "height": 64,
    "pre_history_years": 500,
    "species_templates": ["human"],  // or custom definitions
    "disaster_frequency": "medium",
    "resource_richness": "normal"
  }
}
```

---

## 8. Implementation Phases

### Phase 1: Core World Generation (4-6 weeks)

**1.1 Project Setup**
- Rust project with Cargo workspace
- Basic HTTP server (Axum or Actix-web)
- Storage directory management
- Configuration system

**1.2 Geography Engine**
- Voronoi generation with Lloyd relaxation
- Elevation assignment with domain constraints
- Basic plate tectonics simulation
- River generation (gradient descent paths)
- Erosion simulation

**1.3 Climate & Biomes**
- Climate zone calculation
- Biome assignment matrix
- Basic weather patterns

**1.4 Resource System**
- Resource category definitions
- Biome-based spawning rules
- Resource quantity calculation

**Deliverable:** Generate a complete earthlike planet with geography, biomes, and resources.

### Phase 2: History Generation (4-6 weeks)

**2.1 Being/Species System**
- Species template definition format (YAML/JSON)
- Basic human template with default behaviors
- Species injection architecture

**2.2 Civilization Emergence**
- Settlement spawning algorithm
- Population growth model
- Group hierarchy (bands -> tribes -> nations)

**2.3 Event Generation**
- Event probability system
- Event effect application
- Event types: settlement, war, migration, plague, discovery
- Historical record keeping

**2.4 Notable Figures**
- Figure generation from events
- Biography system
- Impact scoring

**2.5 Historical Artifacts**
- Artifact creation conditions
- Artifact effects
- Cataclysmic event system (rare)

**Deliverable:** Generate configurable years of history with events, figures, and artifacts.

### Phase 3: Persistence & API (2-3 weeks)

**3.1 Storage Layer**
- Tarball creation/extraction
- JSON serialization of all entities
- World listing, loading, saving, deletion

**3.2 HTTP API**
- All endpoints from Section 7
- Error handling
- Request validation

**Deliverable:** Worlds can be saved, loaded, and listed via API.

### Phase 4: Visualization (3-4 weeks)

**4.1 HTML/Canvas Map**
- Biome color mapping
- Zoom and pan controls
- Region highlighting

**4.2 History Viewer**
- Timeline rendering
- Event filtering
- Figure profiles

**4.3 Dashboard**
- World state summary
- Current year display
- Active events

**Deliverable:** Browser-based read-only visualization of generated worlds.

### Phase 5: Faction System (Phase 2 - Future)

This is explicitly deferred to after history generation is complete.

**5.1 SWN-Inspired Faction Stats**
- Faction attributes (influence, territory, resources)
- Faction tags and special abilities
- Goal types (conquer, wealth, knowledge, etc.)

**5.2 Faction Turn Resolution**
- Turn-based action resolution
- Faction interactions (trade, war, diplomacy)
- Goal achievement tracking

**5.3 User Faction Control**
- Assign user to control a faction
- Faction action input
- Turn execution

**Deliverable:** Users can take control of a faction and compete/cooperate with AI factions.

---

## 9. Configuration Reference

### 9.1 World Generation Config

```yaml
world:
  name: "World Name"
  seed: 12345  # Optional, random if omitted
  
  dimensions:
    width: 64   # Max 64 per requirements
    height: 64  # Max 64 per requirements
    
  time:
    pre_history_years: 500  # 0 for none, configurable
    time_scale: "years"
    
  geography:
    erosion_iterations: 100
    mountain_roughness: 0.5
    sea_level: 0.3  # Percentage of map as ocean
    
  climate:
    axial_tilt: 23.5  # Degrees, earthlike
    disaster_frequency: "medium"  # low, medium, high
    year_length_days: 365
    
  resources:
    richness: "normal"  # poor, normal, rich, abundant
    mineral_spawn_rate: 0.15
    organic_spawn_rate: 0.25
    
  species:
    - type: "human"
      population_factor: 1.0
      expansion_rate: 0.7
```

### 9.2 Species Template Example

```yaml
species:
  name: "Human"
  plural: "Humans"
  
  traits:
    - name: "Adaptable"
      description: "Can settle in varied biomes"
      biome_compatibility: 0.8  # 80% of biomes
    - name: "Curious"
      description: "Higher discovery rates"
      discovery_bonus: 0.15
      
  base_stats:
    reproduction_rate: 0.02
    life_expectancy: 70
    food_requirement: 1.0
    
  society_types:
    - name: "Tribe"
      min_population: 50
      max_population: 500
    - name: "Chiefdom"
      min_population: 500
      max_population: 10000
    - name: "Nation"
      min_population: 10000
```

---

## 10. File Structure

```
world-factory/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── config/
│   │   └── mod.rs
│   ├── world/
│   │   ├── mod.rs
│   │   ├── generation/
│   │   │   ├── mod.rs
│   │   │   ├── geography.rs    # Voronoi, elevation, plates
│   │   │   ├── hydrology.rs     # Rivers, groundwater
│   │   │   ├── climate.rs       # Weather, biomes
│   │   │   └── resources.rs     # Resource spawning
│   │   ├── entities/
│   │   │   ├── mod.rs
│   │   │   ├── planet.rs
│   │   │   ├── biome.rs
│   │   │   ├── resource.rs
│   │   │   └── polygon.rs
│   │   └── time/
│   │       ├── mod.rs
│   │       ├── events.rs
│   │       ├── figures.rs
│   │       └── disasters.rs
│   ├── history/
│   │   ├── mod.rs
│   │   ├── beings.rs           # Species templates
│   │   ├── societies.rs        # Factions, cultures
│   │   └── civilization.rs    # Settlement, growth
│   ├── persistence/
│   │   ├── mod.rs
│   │   ├── storage.rs
│   │   └── serializer.rs
│   └── api/
│       ├── mod.rs
│       ├── routes.rs
│       └── handlers.rs
├── web/
│   ├── index.html
│   ├── css/
│   │   └── styles.css
│   └── js/
│       ├── app.js
│       ├── map-view.js
│       ├── timeline.js
│       └── dashboard.js
├── tests/
│   ├── world_generation_tests.rs
│   └── history_tests.rs
├── examples/
│   └── basic_world.yaml
└── README.md
```

---

## 11. Algorithm Notes

### 11.1 Voronoi + Lloyd Relaxation

Unlike fractal noise approaches, this graph-based method:
- Produces recognizable regions (not just noise)
- Allows constraint-based elevation (gameplay-directed)
- Rivers flow logically from mountains to coast
- Coastlines are guaranteed to form closed islands

Reference: http://www-cs-students.stanford.edu/~amitp/game-programming/polygon-map-generation/

### 11.2 Tectonic Simulation (Simplified)

- Divide polygons into 5-10 plates randomly
- Identify plate edges (polygons adjacent to different plates)
- Edge polygons get +elevation (mountain building)
- Some edges get volcanic activity
- Interior plates have slower erosion

### 11.3 Erosion Model

Simple fluvial erosion:
- For each river, calculate water volume based on drainage area
- Erode terrain proportional to water volume and gradient
- Apply over multiple iterations for realistic canyon formation

### 11.4 Event Probability

Events trigger based on:
```
P(event) = base_rate * modifier(world_state) * modifier(location)
```

Example: War probability increases with:
- Shared border length
- Resource competition
- Historical grievances (prior wars)
- Population pressure

---

## 12. Future Considerations (Out of Scope for Phase 1-4)

- Multiplayer/world sharing
- Custom being species via UI
- Faction control and turn resolution (Phase 5)
- Save/load simulation state mid-run
- Plugin system for custom event types
- 3D globe visualization
- Sound/ambient audio
- Procedural language generation (Dwarf Fortress style)

---

## 13. Glossary

| Term | Definition |
|------|------------|
| Polygon | A single region in the Voronoi mesh, the fundamental unit of world geography |
| Biome | Regional climate and ecology (desert, forest, tundra, etc.) |
| Tectonic Plate | Large section of crust that moves and interacts with others |
| Being | A sapient species (human, elf, or custom-defined) |
| Society | A group of beings organized under shared governance |
| Faction | A society with goals and resources (SWN-inspired) |
| Artifact | A rare, powerful item that can affect the world |
| Pre-history | The simulated past before "present day" |

---

## 14. References

1. Amit Patel's Polygon Map Generation: http://www-cs-students.stanford.edu/~amitp/game-programming/polygon-map-generation/
2. Dwarf Fortress World Generation: https://dwarffortresswiki.org/index.php/World_generation
3. Stars Without Number Faction System: https://d0ngiovanni.github.io/swn-faction-spreadsheet/
4. Voronoi Diagrams: https://en.wikipedia.org/wiki/Voronoi_diagram
5. Lloyd's Algorithm: https://en.wikipedia.org/wiki/Lloyd%27s_algorithm
