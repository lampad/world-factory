# Sprint 6: Natural Wonders, Property Tests & Phase 4 Enhancements

## Sprint Goal

Implement the remaining high-priority features (Natural Wonders, Property Tests) and complete Phase 4 visualization enhancements that were marked partial in GOAL.md.

---

## Tasks

- [x] 🔄Implement Natural Wonders generation system
  - [x] rust-coder: Add `NaturalWonders` field to `Geography` struct; update `Geography::new()` to initialize empty `NaturalWonders`; expose `natural_wonders_mut()` getter on Geography
  - [x] rust-coder: Create `WonderGenerator` struct in `src/world/generation/wonders.rs` with `detect_wonders(&mut self, geography: &mut Geography)` method that does basic detection for 3 simple wonder types (mountain peaks, waterfalls, great lakes)
  - [x] rust-coder: Wire wonder detection into `GeographyGenerator::generate()` after resource spawning (step 10); pass rng to WonderGenerator
  - [x] rust-coder: Implement mountain_peak detection (find highest elevation polygon not ocean, use WonderNames::mountain_peak); implement waterfall detection (find river crossing polygon with elevation drop > 0.15 to neighbor); implement great_lake detection (find inland cluster of 3+ coast polygons that are not ocean)
  - [x] _reviewer: Run `cargo test`, verify Geography has natural_wonders field, verify WonderGenerator compiles, verify basic 3 wonder types generate for world with seed=42
  - [x] rust-coder: Add canyon detection (chain of 4+ river polygons with high elevation variance); add reef detection (cluster of coastal polygons in warm temperature > 0.6); add ancient_forest detection (biome cluster of forest/tundra type)
  - [x] rust-coder: Write tests: test_natural_wonders_generated (verifies at least 2 wonders exist), test_mountain_peak_has_elevation (verifies highest polygon selected), test_canyon_has_river (verifies river polygons present)
  - [x] _reviewer: Create world with seed=42, verify at least 3 natural wonders exist in generated planet, confirm wonders reference valid polygon IDs, confirm all tests pass

- [x] Add property-based tests for core invariants
  - [x] rust-coder: Implement test_voronoi_validity_all_seeds (iterates seeds 0-100, verifies all polygons have >= 3 vertices), test_determinism_all_seeds (verifies same seed + same config produces identical polygon mesh), test_elevation_constraints (coast polygons have elevation ~= sea_level within 0.05 tolerance), test_biome_coherence (no ocean-desert transitions without intermediate biome); use proptest or custom implementation with Rng
  - [x] _reviewer: Run `cargo test` and confirm property tests pass across 100 seeds, verify determinism test passes for seeds 0-50

- [x] Complete Phase 4 visualization enhancements
  - [x] rust-coder: Add political boundaries overlay to map-view.js (display society territory boundaries with distinct colors per society), add detailed figure profiles to app.js or new figures.js (full biography display, deed timeline, related events links), add resource summary charts to dashboard.js, add active disasters display section to dashboard; wire all to API endpoints
  - [x] _reviewer: In browser, load a world with history, verify political overlay toggles correctly, verify figure profile shows biography and deeds, verify dashboard shows resource summary charts, verify disaster section shows recent disaster events

- [x] Run full verification gate
  - [x] rust-coder: Run `cargo fmt && cargo clippy && cargo test && cargo build`; fix any issues; ensure all new tests pass
  - [x] _reviewer: Confirm all tests pass, build succeeds with no new warnings, and browser verification shows all Phase 4 enhancements working

---

## Definition of Done

### Code Quality
- [x] `cargo fmt` passes
- [x] `cargo clippy` passes (allow existing warnings as baseline)
- [x] `cargo test` passes with new tests added
- [x] `cargo build --release` compiles

### Natural Wonders
- [x] At least 7 wonder types implemented (canyon, falls, mountain, reef, caves, grove, ancient forest)
- [x] Wonders are detected and attached to planet during generation
- [x] Tests verify wonders exist in generated worlds

### Property Tests
- [x] Voronoi validity tested across 100 seeds
- [x] Determinism verified for seeds 0-50
- [x] Elevation constraints hold for coast polygons
- [x] Biome coherence verified (no invalid transitions)

### Phase 4 Enhancements
- [x] Political boundaries overlay renders on map with distinct colors per society
- [x] Figure profiles show full biography and deed timeline
- [x] Dashboard displays resource summary charts
- [x] Dashboard displays recent disaster events
- [x] All overlays toggle correctly in UI

### Testing
- [x] `cargo test` passes with property tests included
- [x] Manual browser verification of all Phase 4 enhancements

---

## Notes

- **Branch**: Continue from `phase-1`
- **Focus**: High-priority unimplemented features from Section 9 plus Phase 4 completion
- **Key Files**:
  - `src/world/generation/` — add natural wonders detection
  - `src/world/entities/` — add NaturalWonder type
  - `tests/` — add property tests
  - `web/js/` — enhance map, dashboard, figures components