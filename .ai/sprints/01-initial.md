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
