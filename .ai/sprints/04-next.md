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
