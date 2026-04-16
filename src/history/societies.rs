//! Societies and factions
//!
//! Social organization of beings in the world.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A society/group of beings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Society {
    /// Unique identifier
    pub id: Uuid,

    /// Society name
    pub name: String,

    /// Species type
    pub species: String,

    /// Society type (Tribe, Chiefdom, Nation)
    pub society_type: String,

    /// Current population
    pub population: u32,

    /// Territory (polygon IDs)
    #[serde(default)]
    pub territory: Vec<u32>,

    /// Capital polygon ID
    #[serde(default)]
    pub capital_id: Option<u32>,

    /// Government type
    #[serde(default)]
    pub government_type: String,

    /// Culture/cultural identifiers
    #[serde(default)]
    pub culture: Vec<String>,

    /// Technology level (0.0 - 1.0)
    #[serde(default)]
    pub technology_level: f64,

    /// Relationships with other societies
    #[serde(default)]
    pub relationships: Vec<Relationship>,
}

/// A relationship between two societies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    /// Other society ID
    pub other_id: Uuid,

    /// Relationship type
    pub relation_type: RelationType,

    /// Strength of relationship (-1.0 to 1.0)
    #[serde(default)]
    pub strength: f64,
}

/// Type of relationship
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RelationType {
    Ally,
    Friendly,
    Neutral,
    Unfriendly,
    Hostile,
    War,
}

impl RelationType {
    /// Get the default strength for a relation type
    pub fn default_strength(&self) -> f64 {
        match self {
            RelationType::Ally => 0.8,
            RelationType::Friendly => 0.5,
            RelationType::Neutral => 0.0,
            RelationType::Unfriendly => -0.3,
            RelationType::Hostile => -0.6,
            RelationType::War => -1.0,
        }
    }
}

impl Society {
    /// Create a new society
    pub fn new(name: String, species: String, society_type: String, population: u32) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            species,
            society_type,
            population,
            territory: Vec::new(),
            capital_id: None,
            government_type: "unknown".to_string(),
            culture: Vec::new(),
            technology_level: 0.3,
            relationships: Vec::new(),
        }
    }

    /// Check if can absorb another society
    pub fn can_absorb(&self, other: &Society) -> bool {
        self.species == other.species && self.society_type == other.society_type
    }

    /// Add territory
    pub fn add_territory(&mut self, polygon_id: u32) {
        if !self.territory.contains(&polygon_id) {
            self.territory.push(polygon_id);
        }
    }

    /// Remove territory
    pub fn remove_territory(&mut self, polygon_id: u32) {
        self.territory.retain(|&id| id != polygon_id);
    }

    /// Get territory size
    pub fn territory_size(&self) -> usize {
        self.territory.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_society_creation() {
        let society = Society::new(
            "Kingdom of Example".to_string(),
            "human".to_string(),
            "Nation".to_string(),
            50000,
        );

        assert!(society.territory.is_empty());
        assert_eq!(society.population, 50000);
    }

    #[test]
    fn test_territory_management() {
        let mut society = Society::new(
            "Test Kingdom".to_string(),
            "human".to_string(),
            "Nation".to_string(),
            10000,
        );

        society.add_territory(1);
        society.add_territory(2);
        society.add_territory(1); // Duplicate

        assert_eq!(society.territory.len(), 2);
        assert!(society.territory.contains(&1));
        assert!(society.territory.contains(&2));
        assert!(!society.territory.contains(&3));
    }
}
