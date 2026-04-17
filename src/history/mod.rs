//! History module - Placeholder for Phase 2
//!
//! Will contain beings, societies, events, figures, and artifacts.

#[allow(dead_code)]
pub mod artifacts;
#[allow(dead_code)]
pub mod beings;
#[allow(dead_code)]
pub mod events;
#[allow(dead_code)]
pub mod factions;
#[allow(dead_code)]
pub mod figures;
#[allow(dead_code)]
pub mod simulation;
#[allow(dead_code)]
pub mod societies;
#[allow(dead_code)]
pub mod state;

pub use artifacts::Artifact;
pub use events::HistoricalEvent;
pub use figures::HistoricalFigure;
pub use societies::Settlement;
pub use state::HistoryState;
