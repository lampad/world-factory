# Sprint 3: Persistence, API & Visualization

## Sprint Goal

Complete the remaining phases: full HTTP API with persistence layer (Phase 3) and browser-based visualization (Phase 4).

---

## Tasks

- [x] Implement full HTTP API with persistence layer
  - [x] rust-coder: Wire tarball save/load to API handlers, implement all missing endpoints (world export as .wfw, paginated events, figures list), add proper error handling with structured error responses, implement config validation at API boundary, write integration tests for save/load/export cycle
  - [x] _reviewer: Verify all endpoints return correct status codes, verify 404 for missing worlds, verify .wfw export and re-import produces identical data

- [x] ❌Build HTML/Canvas visualization SPA
  - [x] rust-coder: Implement biome color rendering on canvas, add pan (mouse drag) and zoom (wheel, 0.5x-4x) controls, implement polygon click with tooltip, build timeline component with event filtering, build dashboard with world state summary, create responsive CSS layout
  - [x] _reviewer: Load a world in browser, verify map renders with correct biome colors, verify pan/zoom work smoothly, verify timeline scrolls and filters function, check responsive layout on mobile viewport

---

## Definition of Done

### Code Quality
- [x] `cargo fmt` passes
- [x] `cargo clippy` passes (allow existing warnings as baseline)
- [x] `cargo test` passes with all tests
- [x] `cargo build --release` compiles

### Phase 3 Functionality
- [x] `POST /api/v1/worlds` creates world and persists to tarball
- [x] `GET /api/v1/worlds` lists all worlds with metadata
- [x] `GET /api/v1/worlds/:id` returns world metadata
- [x] `GET /api/v1/worlds/:id/planet` returns full planet data
- [x] `GET /api/v1/worlds/:id/map` returns render-ready polygon data
- [x] `GET /api/v1/worlds/:id/history` returns history summary
- [x] `GET /api/v1/worlds/:id/history/events` returns paginated events
- [x] `GET /api/v1/worlds/:id/figures` returns notable figures
- [x] `GET /api/v1/worlds/:id/export` downloads .wfw tarball
- [x] `DELETE /api/v1/worlds/:id` deletes world (returns 404 after deletion)
- [x] Save/load roundtrip preserves data integrity

### Phase 4 Functionality
- [x] Map renders with correct biome colors per polygon
- [x] Pan and zoom controls work (0.5x to 4x zoom range)
- [x] Clicking polygon shows tooltip with region info
- [x] Timeline displays events chronologically with filtering
- [x] Dashboard shows world state summary (year, population, societies)
- [x] SPA is responsive on mobile viewport

### Testing
- [x] Integration test: create world via API → retrieve → delete → verify 404
- [x] Integration test: export .wfw → re-import → verify data integrity
- [x] Manual browser verification of visualization features

---

## Notes

- **Branch**: Continue from `phase-1`
- **Focus**: Phase 3 (Persistence/API) and Phase 4 (Visualization) only — no Phase 5 work
- **Key Files**:
  - `src/persistence/storage.rs` — tarball save/load
  - `src/api/handlers.rs` — endpoint handlers
  - `src/api/routes.rs` — route definitions
  - `web/index.html` — SPA entry point
  - `web/js/` — canvas rendering and interaction
  - `tests/` — integration tests for persistence
