//! World module
//!
//! Core types for world generation and state management.

pub mod entities;
pub mod generation;


// Re-export for public API
pub use entities::Planet;

// Import WorldMetadata from persistence
use crate::history::HistoryState;
use crate::persistence::WorldMetadata;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A generated world
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct World {
    /// Unique identifier
    pub id: Uuid,

    /// World name
    pub name: String,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last modified timestamp
    pub updated_at: DateTime<Utc>,

    /// Current year in world timeline
    #[serde(default)]
    pub current_year: i32,

    /// Generation configuration used
    #[serde(default)]
    pub config: super::config::WorldConfig,

    /// The planet
    pub planet: Planet,

    /// Generation seed (for reproducibility)
    #[serde(default)]
    pub seed: u64,

    /// Historical data (events, figures, settlements, artifacts)
    #[serde(default)]
    pub history: HistoryState,
}

impl World {
    /// Create a new world with given config
    pub fn new(
        name: String,
        config: super::config::WorldConfig,
        planet: Planet,
        seed: u64,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name,
            created_at: now,
            updated_at: now,
            current_year: 0,
            config,
            planet,
            seed,
            history: HistoryState::new(),
        }
    }

        /// Get the planet
    #[allow(dead_code)]
    pub fn planet(&self) -> &Planet {
        &self.planet
    }

    /// Get planet mutably
    #[allow(dead_code)]
    pub fn planet_mut(&mut self) -> &mut Planet {
        &mut self.planet
    }

    /// Get history reference
    #[allow(dead_code)]
    pub fn history(&self) -> &HistoryState {
        &self.history
    }

    /// Get history mutably
    #[allow(dead_code)]
    pub fn history_mut(&mut self) -> &mut HistoryState {
        &mut self.history
    }

    /// Advance time by a number of years
    #[allow(dead_code)]
    pub fn advance_time(&mut self, years: i32) {
        self.current_year += years;
        self.updated_at = Utc::now();
    }

    /// Get world metadata for API responses
    pub fn metadata(&self) -> WorldMetadata {
        WorldMetadata {
            id: self.id,
            name: self.name.clone(),
            created_at: self.created_at,
            updated_at: self.updated_at,
            current_year: self.current_year,
            config: self.config.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::WorldConfig;

    #[test]
    fn test_world_creation() {
        let mesh = PolygonMesh::new(4, 4);
        let geo = crate::world::entities::Geography::new(mesh);
        let planet = Planet::new("Test World".to_string(), geo);

        let config = WorldConfig::default();
        let world = World::new("My World".to_string(), config, planet, 12345);

        assert_eq!(world.name, "My World");
        assert_eq!(world.current_year, 0);
    }

    #[test]
    fn test_advance_time() {
        let mesh = PolygonMesh::new(4, 4);
        let geo = crate::world::entities::Geography::new(mesh);
        let planet = Planet::new("Test".to_string(), geo);

        let config = WorldConfig::default();
        let mut world = World::new("Test".to_string(), config, planet, 12345);

        world.advance_time(100);
        assert_eq!(world.current_year, 100);

        world.advance_time(50);
        assert_eq!(world.current_year, 150);
    }
}
