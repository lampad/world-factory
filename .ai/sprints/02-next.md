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
