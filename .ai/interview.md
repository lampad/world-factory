# Project Interview

Check boxes and/or fill in blockquotes, then check the completion box at the bottom.

### Q1: Voronoi Implementation Approach

The Voronoi algorithm is the critical blocker (currently produces degenerate polygons). The document suggests using Fortune's algorithm or the `delaunator`/`vorocaine` crate. Are there specific constraints on which approach to use, or should I evaluate both options for correctness vs. performance tradeoffs? ---

> Answer:  Evaluate both options and choose the one that produces the most performant and correct results

---

### Q2: Visualization Architecture

The document specifies an HTML/Canvas SPA but doesn't clarify the communication pattern with the Rust API. Should the visualization be: Additionally, should the visualization support: ---

- [ ] Served static files from the same Axum server (embedded in binary via `include_str!`)
- [ ] a completely separate frontend repo
- [ ] or a simple static server configuration
- [x] Real-time updates via WebSocket/SSE
- [ ] client-side polling
- [ ] or static snapshots only (page refresh)
- [ ] No preference

> Notes: Ideal implementation would be a full react app reading the api data and allowing for some interactivity.  Bonus points if a user can assume one of the factions from the react app and play async (this is a nice to have and probably out of scope for MVP, but worth planning for)

---

### Q3: Concurrency Model for World Generation

The document mentions "Generation should be synchronous for small worlds, async (tokio::spawn) for large." What threshold defines "large," and should multiple world generation requests be: ---

- [ ] Queued (one at a time)
- [ ] limited parallelism (max N concurrent generations)
- [ ] unlimited parallelism with resource management
- [x] or user-configurable
- [ ] No preference

> Notes: Have opinionated defaults on what makes sensse

---

### Q4: Seed & Determinism Scope

The document requires "same seed + same config = identical world" but uses multiple RNG-dependent libraries (rand, rand_chacha, noise). Should the deterministic requirement extend to: ---

- [ ] Full determinism including resource spawning randomness
- [ ] world structure only (geography/biomes fixed
- [ ] history/events may vary)
- [ ] or explicit about which subsystems must be deterministic
- [x] No preference

> Notes:

---

### Q5: Deployment Environment

The document doesn't address how World Factory should be deployed. Should this support: --- Would you like me to proceed with assumptions on any of these, or do you have preferences you'd like to share first?

- [ ] Local desktop app (standalone binary)
- [ ] server deployment (headless API)
- [ ] Docker containerization
- [ ] or browser-based via WebAssembly
- [x] No preference

> Notes: Whatever makes the most sense for the architecture. 

---

- [x] All questions answered (check when complete)
