//! Species template definitions
//!
//! Defines the template for species/beings that can inhabit the world.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A species template defining behaviors and traits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesTemplate {
    /// Species name
    pub name: String,

    /// Plural form
    pub plural: String,

    /// Species traits
    pub traits: Vec<SpeciesTrait>,

    /// Base statistics
    pub stats: SpeciesStats,

    /// Society types this species can form
    pub society_types: Vec<SocietyType>,

    /// Biome compatibility (0.0 - 1.0 per biome type)
    #[serde(default)]
    pub biome_compatibility: HashMap<String, f64>,
}

/// A trait that affects species behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesTrait {
    /// Trait name
    pub name: String,

    /// Description
    pub description: String,

    /// Effect modifiers (stored as generic key-value for flexibility)
    #[serde(default)]
    pub modifiers: HashMap<String, f64>,
}

/// Base statistics for a species
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesStats {
    /// Reproduction rate (per year)
    #[serde(default = "default_reproduction_rate")]
    pub reproduction_rate: f64,

    /// Life expectancy in years
    #[serde(default = "default_life_expectancy")]
    pub life_expectancy: u32,

    /// Food requirement multiplier
    #[serde(default = "default_food_requirement")]
    pub food_requirement: f64,

    /// Base intelligence (0.0 - 1.0)
    #[serde(default = "default_intelligence")]
    pub intelligence: f64,

    /// Aggression tendency (0.0 - 1.0)
    #[serde(default = "default_aggression")]
    pub aggression: f64,
}

fn default_reproduction_rate() -> f64 {
    0.02
}

fn default_life_expectancy() -> u32 {
    70
}

fn default_food_requirement() -> f64 {
    1.0
}

fn default_intelligence() -> f64 {
    0.8
}

fn default_aggression() -> f64 {
    0.3
}

/// A society type that can be formed
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocietyType {
    /// Type name
    pub name: String,

    /// Minimum population to form
    pub min_population: u32,

    /// Maximum population for this type
    pub max_population: u32,

    /// Government type
    #[serde(default)]
    pub government_type: String,
}

impl Default for SpeciesTemplate {
    fn default() -> Self {
        Self::human()
    }
}

impl SpeciesTemplate {
    /// Create the default human template
    pub fn human() -> Self {
        let mut modifiers = HashMap::new();
        modifiers.insert("discovery_bonus".to_string(), 0.15);

        let mut biome_compat = HashMap::new();
        biome_compat.insert("desert".to_string(), 0.3);
        biome_compat.insert("tundra".to_string(), 0.4);
        biome_compat.insert("arctic".to_string(), 0.2);

        Self {
            name: "Human".to_string(),
            plural: "Humans".to_string(),
            traits: vec![SpeciesTrait {
                name: "Curious".to_string(),
                description: "Higher discovery rates".to_string(),
                modifiers,
            }],
            stats: SpeciesStats {
                reproduction_rate: 0.02,
                life_expectancy: 70,
                food_requirement: 1.0,
                intelligence: 0.8,
                aggression: 0.3,
            },
            society_types: vec![
                SocietyType {
                    name: "Tribe".to_string(),
                    min_population: 50,
                    max_population: 500,
                    government_type: "council".to_string(),
                },
                SocietyType {
                    name: "Chiefdom".to_string(),
                    min_population: 500,
                    max_population: 10000,
                    government_type: "hereditary".to_string(),
                },
                SocietyType {
                    name: "Nation".to_string(),
                    min_population: 10000,
                    max_population: u32::MAX,
                    government_type: "varied".to_string(),
                },
            ],
            biome_compatibility: biome_compat,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_human_template() {
        let human = SpeciesTemplate::human();
        assert_eq!(human.name, "Human");
        assert_eq!(human.stats.life_expectancy, 70);
        assert_eq!(human.society_types.len(), 3);
    }
}
