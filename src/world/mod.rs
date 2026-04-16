//! World module
//!
//! Core types for world generation and state management.

pub mod entities;
pub mod generation;

use entities::{Planet, PolygonMesh};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A generated world
#[derive(Debug, Clone, Serialize, Deserialize)]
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
}

impl World {
    /// Create a new world with given config
    pub fn new(name: String, config: super::config::WorldConfig, planet: Planet, seed: u64) -> Self {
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
        }
    }

    /// Get the planet
    pub fn planet(&self) -> &Planet {
        &self.planet
    }

    /// Get planet mutably
    pub fn planet_mut(&mut self) -> &mut Planet {
        &mut self.planet
    }

    /// Advance time by a number of years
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

/// World metadata for listing and API responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldMetadata {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub current_year: i32,
    pub config: super::config::WorldConfig,
}

impl WorldMetadata {
    /// Create from World
    pub fn from_world(world: &World) -> Self {
        WorldMetadata {
            id: world.id,
            name: world.name.clone(),
            created_at: world.created_at,
            updated_at: world.updated_at,
            current_year: world.current_year,
            config: world.config.clone(),
        }
    }

    /// Get a summary description
    pub fn summary(&self) -> String {
        format!(
            "{} (Year {}, {}x{})",
            self.name,
            self.current_year,
            self.config.dimensions.width,
            self.config.dimensions.height
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_world_creation() {
        let mesh = crate::world::entities::PolygonMesh::new(4, 4);
        let geo = crate::world::entities::Geography::new(mesh);
        let planet = crate::world::entities::Planet::new("Test World".to_string(), geo);

        let config = crate::config::WorldConfig::default();
        let world = World::new("My World".to_string(), config, planet, 12345);

        assert_eq!(world.name, "My World");
        assert_eq!(world.current_year, 0);
    }

    #[test]
    fn test_advance_time() {
        let mesh = crate::world::entities::PolygonMesh::new(4, 4);
        let geo = crate::world::entities::Geography::new(mesh);
        let planet = crate::world::entities::Planet::new("Test".to_string(), geo);

        let config = crate::config::WorldConfig::default();
        let mut world = World::new("Test".to_string(), config, planet, 12345);

        world.advance_time(100);
        assert_eq!(world.current_year, 100);

        world.advance_time(50);
        assert_eq!(world.current_year, 150);
    }
}
