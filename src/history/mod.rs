//! History module - Placeholder for Phase 2
//!
//! Will contain beings, societies, events, figures, and artifacts.

pub mod artifacts;
pub mod beings;
pub mod events;
pub mod factions;
pub mod figures;
pub mod simulation;
pub mod societies;
pub mod state;

pub use artifacts::Artifact;
pub use beings::{
    Behavior, BehaviorCategory, BehaviorTrigger, GovernmentType, SocietyType, SpeciesError,
    SpeciesStats, SpeciesTemplate, Trait, TraitModifiers, TriggerType, CHIEFDOM_MAX_POPULATION,
    CHIEFDOM_MIN_POPULATION, NATION_MIN_POPULATION, TRIBE_MAX_POPULATION, TRIBE_MIN_POPULATION,
};
pub use events::HistoricalEvent;
pub use factions::{Faction, FactionError};
pub use figures::HistoricalFigure;
pub use simulation::{simulate_history, SimulationResult, SimulationStats};
pub use societies::Settlement;
pub use state::HistoryState;
