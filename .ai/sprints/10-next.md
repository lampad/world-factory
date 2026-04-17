# Sprint 10: Phase 4 Verification & Phase 5 Foundation

## Sprint Goal

Verify Phase 4 visualization enhancements actually work in browser (confirmed missing in GOAL.md), complete the natural wonders and property test fixes started in Sprint 7, and lay the foundation for Phase 5 faction system.

---

## Tasks

- [x] Verify Phase 4 browser implementation end-to-end
  - [x] rust-coder: Run `cargo build && cargo run`, then open browser to http://localhost:3000; generate a test world; verify in browser: map renders with biome colors, pan/zoom works, clicking polygon shows tooltip, timeline displays events, dashboard shows world state; document any UI elements from Section 9.3 that are missing or broken
  - [x] _reviewer: Manually test each Phase 4 feature in browser and report which items from Section 9.3 (political boundaries, figure profiles, dashboard charts, disaster display) are working vs missing

- [x] Fix and verify property tests for determinism and neighbor symmetry
  - [x] rust-coder: Run `cargo test test_determinism_all_seeds` and `cargo test test_neighbor_symmetry_all_seeds`; if they fail, fix HashMap iteration order in voronoi.rs by using BTreeMap or sorted key iteration; fix neighbor symmetry by ensuring reciprocal neighbor relationships; run tests until they pass for seeds 0-100
  - [x] _reviewer: Run property tests and confirm they pass for all 100 seeds; verify no asymmetric neighbors exist in any generated mesh

- [x] Verify natural wonders are generated and accessible via API
  - [x] rust-coder: Generate a world via API, then call `GET /api/v1/worlds/:id/planet` and verify `natural_wonders` array is present and has >= 2 entries; check that each wonder has valid `polygon_id`, `name`, and `wonder_type`; if natural_wonders field is missing or empty, implement it per Sprint 6 spec
  - [x] _reviewer: Call API endpoints and verify natural wonders appear in planet data; confirm all wonder polygon_ids reference valid polygons

- [x] Add Phase 5 faction data structures (foundation only)
  - [x] rust-coder: Create `src/history/factions.rs` with `Faction` struct containing: name, species, government_type, goals (Vec<String>), influence_rating, territory (Vec<PolygonId>), resources, traits; implement Serialize/Deserialize; add `Faction::new()` constructor with validation; do NOT implement turn resolution or AI behavior yet
  - [x] _reviewer: Verify faction struct compiles, serializes/deserializes correctly, and tests pass

---

## Definition of Done

### Browser Verification
- [x] Map renders with correct biome colors on canvas
- [x] Pan (mouse drag) and zoom (scroll wheel, 0.5x-4x) controls function
- [x] Clicking polygon shows tooltip with region info
- [x] Timeline displays events chronologically with type filtering
- [x] Dashboard shows world state summary (year, population, societies)
- [x] Section 9.3 items verified: political boundaries overlay, figure profiles, dashboard charts, disaster display (document which work vs which need fixes)

### Property Tests Fixed
- [x] `test_determinism_all_seeds` passes for seeds 0-100
- [x] `test_neighbor_symmetry_all_seeds` passes for seeds 0-100
- [x] No HashMap iteration order bugs remain in voronoi.rs

### Natural Wonders
- [x] `natural_wonders` field exists in planet geography data
- [x] >= 2 natural wonders generated per 32x32 world
- [x] Wonder polygon_ids are valid

### Faction Foundation
- [x] `Faction` struct defined with required fields
- [x] Serialization/deserialization works
- [x] No turn resolution or AI behavior implemented (Phase 5)

### Code Quality
- [x] `cargo fmt` passes
- [x] `cargo clippy` passes (allow existing warnings as baseline)
- [x] `cargo test` passes with all tests
- [x] `cargo build --release` compiles

---

## Notes

- **Branch**: Continue from `phase-1`
- **Focus**: Verify Sprint 6 claims actually work in browser, fix remaining property test bugs, complete Phase 5 foundation
- **Key Files**:
  - `src/world/generation/voronoi.rs` — fix property test bugs
  - `src/history/factions.rs` — Phase 5 foundation (new file)
  - `web/` — browser verification
  - API endpoints — verify natural_wonders data
