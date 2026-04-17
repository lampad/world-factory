# Sprint 7: Fix Property Test Bugs & Complete Phase 4 Verification

## Sprint Goal

Fix the two known bugs blocking property tests (determinism and neighbor symmetry), then verify Phase 4 visualization works end-to-end in browser.

---

## Tasks

- [x] Fix HashMap iteration non-determinism in Voronoi generation
  - [x] rust-coder: Identify where HashMap iteration order affects deterministic output in Voronoi generation; replace HashMap with BTreeMap or use deterministic iteration order (sorted keys) where the iteration order affects polygon/neighbor ordering; verify fix with `cargo test test_determinism_all_seeds` passing for seeds 0-100
  - [x] _reviewer: Run property test with 100 seeds and confirm deterministic output; verify same seed + same config produces identical polygon mesh

- [x] Fix neighbor symmetry bug in find_neighbors() heuristic
  - [x] rust-coder: Review `find_neighbors()` implementation in voronoi.rs; identify where the heuristic produces asymmetric neighbors; fix by ensuring when polygon A is a neighbor of polygon B, polygon B is also a neighbor of polygon A; add invariant check to prevent future regression; verify `cargo test test_neighbor_symmetry_all_seeds` passes for seeds 0-100
  - [x] _reviewer: Run neighbor symmetry test across 100 seeds; verify all polygon neighbor relationships are symmetric

- [x] Run full verification gate and browser test
  - [x] rust-coder: Run `cargo fmt && cargo clippy && cargo test`; verify all 133+ tests pass with 0 ignored; verify natural wonders appear in generated worlds; start server and verify Phase 4 visualization works (map, timeline, dashboard, figures, disasters)
  - [x] _reviewer: Confirm all tests pass; open browser, load a world, verify map renders with political boundaries overlay, timeline filters work, dashboard shows disasters, figure profiles display biographies

---

## Definition of Done

### Code Quality
- [x] `cargo fmt` passes
- [x] `cargo clippy` passes (allow existing warnings as baseline)
- [x] `cargo test` passes with 133+ tests and 0 ignored
- [x] `cargo build --release` compiles

### Property Tests Fixed
- [x] `test_determinism_all_seeds` passes for seeds 0-100 (no HashMap iteration non-determinism)
- [x] `test_neighbor_symmetry_all_seeds` passes for seeds 0-100 (all neighbor relationships symmetric)
- [x] `test_64x64_world_generation_under_30s` remains ignored but runs successfully with `-- --ignored`

### Phase 4 Visualization (Browser Verification)
- [x] Map renders with biome colors and pan/zoom controls work
- [x] Political boundaries overlay toggles and displays distinct society colors
- [x] Timeline shows events with filtering by type
- [x] Dashboard displays world state summary and active disasters
- [x] Figure profiles show biography and deeds

### Natural Wonders
- [x] Wonders are generated and attached to planet during world generation
- [x] At least 2 natural wonders appear in typical 32x32 world generation

---

## Notes

- **Branch**: Continue from `phase-1`
- **Focus**: Fix the 2 property test bugs that have been blocking full completion
- **Key Files**:
  - `src/world/generation/voronoi.rs` — fix HashMap non-determinism and neighbor symmetry
  - `tests/world_generation_tests.rs` — verify all property tests pass
  - `web/` — browser verification of Phase 4 features
