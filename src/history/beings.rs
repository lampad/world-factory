//! Species and being system
//!
//! Defines species templates, traits, behaviors, and society types
//! for the historical simulation layer.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use thiserror::Error;

/// Errors that can occur during species template operations
#[derive(Error, Debug)]
pub enum SpeciesError {
    #[error("Failed to read template file: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Failed to parse YAML: {0}")]
    ParseError(#[from] serde_yaml::Error),

    #[error("Invalid template: {0}")]
    ValidationError(String),
}

/// Population thresholds for society types
pub const TRIBE_MIN_POPULATION: u32 = 50;
pub const TRIBE_MAX_POPULATION: u32 = 500;
pub const CHIEFDOM_MIN_POPULATION: u32 = 500;
pub const CHIEFDOM_MAX_POPULATION: u32 = 10_000;
pub const NATION_MIN_POPULATION: u32 = 10_000;

// ============================================================================
// Trait System
// ============================================================================

/// A trait that affects species behavior
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Trait {
    /// Unique trait identifier
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Detailed description
    pub description: String,

    /// Effect modifiers applied to various systems
    #[serde(default)]
    pub modifiers: TraitModifiers,
}

/// Modifiers that a trait can apply to game systems
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TraitModifiers {
    /// Discovery/research bonus (multiplicative)
    #[serde(default)]
    pub discovery_bonus: f64,

    /// Population growth modifier (multiplicative)
    #[serde(default)]
    pub growth_modifier: f64,

    /// Resource gathering efficiency (multiplicative)
    #[serde(default)]
    pub resource_efficiency: f64,

    /// Combat strength modifier (multiplicative)
    #[serde(default)]
    pub combat_strength: f64,

    /// Technology advancement speed (multiplicative)
    #[serde(default)]
    pub tech_speed: f64,

    /// Migration willingness (0.0 - 1.0)
    #[serde(default)]
    pub migration_willingness: f64,
}

// ============================================================================
// Behavior System
// ============================================================================

/// Describes how a species behaves in different situations
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Behavior {
    /// Unique behavior identifier
    pub id: String,

    /// Behavior name
    pub name: String,

    /// Category of behavior
    pub category: BehaviorCategory,

    /// Probability weights for different actions (sum to 1.0)
    #[serde(default)]
    pub action_weights: HashMap<String, f64>,

    /// Environmental triggers
    #[serde(default)]
    pub triggers: Vec<BehaviorTrigger>,
}

/// Categories of behaviors
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BehaviorCategory {
    ResourceGathering,
    Conflict,
    Diplomatic,
    Expansion,
    Environmental,
}

impl BehaviorCategory {
    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "resource_gathering" | "resource" => Some(Self::ResourceGathering),
            "conflict" | "war" => Some(Self::Conflict),
            "diplomatic" | "diplomacy" => Some(Self::Diplomatic),
            "expansion" => Some(Self::Expansion),
            "environmental" | "environment" => Some(Self::Environmental),
            _ => None,
        }
    }
}

/// Triggers that activate certain behaviors
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BehaviorTrigger {
    /// Trigger type
    pub trigger_type: TriggerType,

    /// Threshold value
    pub threshold: f64,

    /// Behavior to activate when triggered
    pub behavior_id: String,
}

/// Types of behavioral triggers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerType {
    Overpopulation,
    ResourceScarcity,
    Threatened,
    Opportunity,
    Random,
}

impl TriggerType {
    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "overpopulation" => Some(Self::Overpopulation),
            "resource_scarcity" | "scarcity" => Some(Self::ResourceScarcity),
            "threatened" | "threat" => Some(Self::Threatened),
            "opportunity" | "weak_neighbor" => Some(Self::Opportunity),
            "random" => Some(Self::Random),
            _ => None,
        }
    }
}

// ============================================================================
// Species Template
// ============================================================================

/// A species template defining behaviors and traits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesTemplate {
    /// Unique species identifier
    pub id: String,

    /// Species name (singular)
    pub name: String,

    /// Plural form of name
    pub plural: String,

    /// Species traits
    pub traits: Vec<Trait>,

    /// Behavioral patterns
    #[serde(default)]
    pub behaviors: Vec<Behavior>,

    /// Base statistics
    pub stats: SpeciesStats,

    /// Society types this species can form
    pub society_types: Vec<SocietyType>,

    /// Biome compatibility (biome_id -> compatibility 0.0 - 1.0)
    #[serde(default)]
    pub biome_compatibility: HashMap<String, f64>,

    /// Preferred biome IDs
    #[serde(default)]
    pub preferred_biomes: Vec<String>,
}

/// Base statistics for a species
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesStats {
    /// Reproduction rate (per year, as fraction of population)
    #[serde(default = "default_reproduction_rate")]
    pub reproduction_rate: f64,

    /// Mortality rate (per year, as fraction of population)
    #[serde(default = "default_mortality_rate")]
    pub mortality_rate: f64,

    /// Life expectancy in years
    #[serde(default = "default_life_expectancy")]
    pub life_expectancy: u32,

    /// Food requirement multiplier (1.0 = baseline)
    #[serde(default = "default_food_requirement")]
    pub food_requirement: f64,

    /// Intelligence score (0.0 - 1.0)
    #[serde(default = "default_intelligence")]
    pub intelligence: f64,

    /// Aggression tendency (0.0 - 1.0)
    #[serde(default = "default_aggression")]
    pub aggression: f64,

    /// Physical strength (0.0 - 1.0)
    #[serde(default = "default_strength")]
    pub strength: f64,
}

// ============================================================================
// Society Types
// ============================================================================

/// A society type that can be formed by species
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocietyType {
    /// Type identifier
    pub id: String,

    /// Display name
    pub name: String,

    /// Minimum population required to form
    pub min_population: u32,

    /// Maximum population before upgrading
    pub max_population: u32,

    /// Government type
    #[serde(default)]
    pub government_type: GovernmentType,

    /// Description
    #[serde(default)]
    pub description: String,
}

/// Government type for societies
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GovernmentType {
    Council,
    Hereditary,
    Elective,
    Autocratic,
    Democratic,
    Theocratic,
    Varied,
}

impl Default for GovernmentType {
    fn default() -> Self {
        Self::Varied
    }
}

impl GovernmentType {
    /// Parse from string
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "council" => Self::Council,
            "hereditary" => Self::Hereditary,
            "elective" => Self::Elective,
            "autocratic" => Self::Autocratic,
            "democratic" => Self::Democratic,
            "theocratic" => Self::Theocratic,
            _ => Self::Varied,
        }
    }
}

// ============================================================================
// Default Constructors
// ============================================================================

fn default_reproduction_rate() -> f64 {
    0.02
}

fn default_mortality_rate() -> f64 {
    0.01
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

fn default_strength() -> f64 {
    0.5
}

impl Default for SpeciesTemplate {
    fn default() -> Self {
        Self::human()
    }
}

impl SpeciesTemplate {
    /// Create the default human template with Adaptable and Curious traits
    pub fn human() -> Self {
        let mut biome_compat = HashMap::new();
        biome_compat.insert("temperate_forest".to_string(), 0.9);
        biome_compat.insert("grassland".to_string(), 0.85);
        biome_compat.insert("temperate_desert".to_string(), 0.7);
        biome_compat.insert("tundra".to_string(), 0.5);
        biome_compat.insert("taiga".to_string(), 0.4);
        biome_compat.insert("tropical_forest".to_string(), 0.8);
        biome_compat.insert("savanna".to_string(), 0.75);
        biome_compat.insert("desert".to_string(), 0.4);
        biome_compat.insert("arctic".to_string(), 0.3);
        biome_compat.insert("mountain".to_string(), 0.6);

        Self {
            id: "human".to_string(),
            name: "Human".to_string(),
            plural: "Humans".to_string(),
            traits: vec![
                Trait {
                    id: "adaptable".to_string(),
                    name: "Adaptable".to_string(),
                    description:
                        "Able to thrive in diverse environments with reduced biome penalties"
                            .to_string(),
                    modifiers: TraitModifiers {
                        discovery_bonus: 0.0,
                        growth_modifier: 0.1,
                        resource_efficiency: 0.1,
                        combat_strength: 0.0,
                        tech_speed: 0.05,
                        migration_willingness: 0.2,
                    },
                },
                Trait {
                    id: "curious".to_string(),
                    name: "Curious".to_string(),
                    description: "Natural explorers with higher discovery and technology rates"
                        .to_string(),
                    modifiers: TraitModifiers {
                        discovery_bonus: 0.15,
                        growth_modifier: 0.0,
                        resource_efficiency: 0.0,
                        combat_strength: 0.0,
                        tech_speed: 0.2,
                        migration_willingness: 0.1,
                    },
                },
            ],
            behaviors: vec![
                Behavior {
                    id: "exploratory".to_string(),
                    name: "Exploratory".to_string(),
                    category: BehaviorCategory::Expansion,
                    action_weights: [
                        ("explore".to_string(), 0.4),
                        ("settle".to_string(), 0.3),
                        ("trade".to_string(), 0.2),
                        ("conquer".to_string(), 0.1),
                    ]
                    .into_iter()
                    .collect(),
                    triggers: vec![BehaviorTrigger {
                        trigger_type: TriggerType::Random,
                        threshold: 0.1,
                        behavior_id: "exploratory".to_string(),
                    }],
                },
                Behavior {
                    id: "defensive".to_string(),
                    name: "Defensive".to_string(),
                    category: BehaviorCategory::Conflict,
                    action_weights: [
                        ("defend".to_string(), 0.5),
                        ("flee".to_string(), 0.3),
                        ("negotiate".to_string(), 0.15),
                        ("counterattack".to_string(), 0.05),
                    ]
                    .into_iter()
                    .collect(),
                    triggers: vec![BehaviorTrigger {
                        trigger_type: TriggerType::Threatened,
                        threshold: 0.5,
                        behavior_id: "defensive".to_string(),
                    }],
                },
            ],
            stats: SpeciesStats {
                reproduction_rate: 0.02,
                mortality_rate: 0.01,
                life_expectancy: 70,
                food_requirement: 1.0,
                intelligence: 0.8,
                aggression: 0.3,
                strength: 0.5,
            },
            society_types: vec![
                SocietyType {
                    id: "tribe".to_string(),
                    name: "Tribe".to_string(),
                    min_population: TRIBE_MIN_POPULATION,
                    max_population: TRIBE_MAX_POPULATION,
                    government_type: GovernmentType::Council,
                    description: "Small kin-based groups with collective decision making"
                        .to_string(),
                },
                SocietyType {
                    id: "chiefdom".to_string(),
                    name: "Chiefdom".to_string(),
                    min_population: CHIEFDOM_MIN_POPULATION,
                    max_population: CHIEFDOM_MAX_POPULATION,
                    government_type: GovernmentType::Hereditary,
                    description: "Larger groups with hierarchical leadership".to_string(),
                },
                SocietyType {
                    id: "nation".to_string(),
                    name: "Nation".to_string(),
                    min_population: NATION_MIN_POPULATION,
                    max_population: u32::MAX,
                    government_type: GovernmentType::Varied,
                    description: "Large organized states with complex governance".to_string(),
                },
            ],
            biome_compatibility: biome_compat,
            preferred_biomes: vec![
                "temperate_forest".to_string(),
                "grassland".to_string(),
                "savanna".to_string(),
            ],
        }
    }
}

// ============================================================================
// Template Loading
// ============================================================================

impl SpeciesTemplate {
    /// Load a species template from a YAML file
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, SpeciesError> {
        let contents = fs::read_to_string(path)?;
        Self::from_yaml(&contents)
    }

    /// Parse a species template from YAML string
    pub fn from_yaml(yaml: &str) -> Result<Self, SpeciesError> {
        let template: SpeciesTemplate = serde_yaml::from_str(yaml)?;
        template.validate()?;
        Ok(template)
    }

    /// Validate the template for required fields and constraints
    pub fn validate(&self) -> Result<(), SpeciesError> {
        if self.id.is_empty() {
            return Err(SpeciesError::ValidationError(
                "Species ID cannot be empty".to_string(),
            ));
        }

        if self.name.is_empty() {
            return Err(SpeciesError::ValidationError(
                "Species name cannot be empty".to_string(),
            ));
        }

        if self.stats.reproduction_rate <= 0.0 {
            return Err(SpeciesError::ValidationError(
                "Reproduction rate must be positive".to_string(),
            ));
        }

        if self.stats.intelligence < 0.0 || self.stats.intelligence > 1.0 {
            return Err(SpeciesError::ValidationError(
                "Intelligence must be between 0.0 and 1.0".to_string(),
            ));
        }

        if self.society_types.is_empty() {
            return Err(SpeciesError::ValidationError(
                "At least one society type is required".to_string(),
            ));
        }

        // Validate society types are in ascending population order
        let mut prev_max = 0u32;
        for st in &self.society_types {
            if st.min_population < prev_max {
                return Err(SpeciesError::ValidationError(format!(
                    "Society type '{}' min population ({}) must be >= previous max ({})",
                    st.name, st.min_population, prev_max
                )));
            }
            if st.max_population < st.min_population {
                return Err(SpeciesError::ValidationError(format!(
                    "Society type '{}' max population ({}) must be >= min ({})",
                    st.name, st.max_population, st.min_population
                )));
            }
            prev_max = st.max_population;
        }

        // Validate trait IDs are unique
        let mut trait_ids = std::collections::HashSet::new();
        for t in &self.traits {
            if !trait_ids.insert(&t.id) {
                return Err(SpeciesError::ValidationError(format!(
                    "Duplicate trait ID: {}",
                    t.id
                )));
            }
        }

        // Validate behavior IDs are unique
        let mut behavior_ids = std::collections::HashSet::new();
        for b in &self.behaviors {
            if !behavior_ids.insert(&b.id) {
                return Err(SpeciesError::ValidationError(format!(
                    "Duplicate behavior ID: {}",
                    b.id
                )));
            }
        }

        Ok(())
    }

    /// Get the appropriate society type for a given population
    pub fn society_type_for_population(&self, population: u32) -> Option<&SocietyType> {
        self.society_types
            .iter()
            .filter(|st| population >= st.min_population && population <= st.max_population)
            .last()
    }

    /// Calculate combined trait modifier bonuses
    pub fn trait_bonus(&self) -> TraitModifiers {
        let mut combined = TraitModifiers::default();
        for trait_item in &self.traits {
            combined.discovery_bonus += trait_item.modifiers.discovery_bonus;
            combined.growth_modifier += trait_item.modifiers.growth_modifier;
            combined.resource_efficiency += trait_item.modifiers.resource_efficiency;
            combined.combat_strength += trait_item.modifiers.combat_strength;
            combined.tech_speed += trait_item.modifiers.tech_speed;
            combined.migration_willingness += trait_item.modifiers.migration_willingness;
        }
        combined
    }

    /// Get biome compatibility for a specific biome
    pub fn biome_compatibility(&self, biome_id: &str) -> f64 {
        self.biome_compatibility
            .get(biome_id)
            .copied()
            .unwrap_or(0.5)
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // ------------------------------------------------------------------------
    // Human Template Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_human_template_creation() {
        let human = SpeciesTemplate::human();
        assert_eq!(human.id, "human");
        assert_eq!(human.name, "Human");
        assert_eq!(human.plural, "Humans");
        assert_eq!(human.traits.len(), 2);
        assert_eq!(human.behaviors.len(), 2);
    }

    #[test]
    fn test_human_has_required_traits() {
        let human = SpeciesTemplate::human();
        let trait_ids: Vec<_> = human.traits.iter().map(|t| t.id.clone()).collect();
        assert!(trait_ids.contains(&"adaptable".to_string()));
        assert!(trait_ids.contains(&"curious".to_string()));
    }

    #[test]
    fn test_human_stats_defaults() {
        let human = SpeciesTemplate::human();
        assert_eq!(human.stats.life_expectancy, 70);
        assert_eq!(human.stats.reproduction_rate, 0.02);
        assert_eq!(human.stats.intelligence, 0.8);
        assert!(human.stats.aggression >= 0.0 && human.stats.aggression <= 1.0);
    }

    #[test]
    fn test_human_biome_compatibility() {
        let human = SpeciesTemplate::human();
        assert_eq!(human.biome_compatibility("temperate_forest"), 0.9);
        assert_eq!(human.biome_compatibility("desert"), 0.4);
        assert_eq!(human.biome_compatibility("arctic"), 0.3);
        // Unknown biome defaults to 0.5
        assert_eq!(human.biome_compatibility("unknown_biome"), 0.5);
    }

    // ------------------------------------------------------------------------
    // Society Type Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_society_types_population_thresholds() {
        let human = SpeciesTemplate::human();

        let tribe = &human.society_types[0];
        assert_eq!(tribe.min_population, TRIBE_MIN_POPULATION);
        assert_eq!(tribe.max_population, TRIBE_MAX_POPULATION);
        assert_eq!(tribe.name, "Tribe");

        let chiefdom = &human.society_types[1];
        assert_eq!(chiefdom.min_population, CHIEFDOM_MIN_POPULATION);
        assert_eq!(chiefdom.max_population, CHIEFDOM_MAX_POPULATION);
        assert_eq!(chiefdom.name, "Chiefdom");

        let nation = &human.society_types[2];
        assert_eq!(nation.min_population, NATION_MIN_POPULATION);
        assert_eq!(nation.max_population, u32::MAX);
        assert_eq!(nation.name, "Nation");
    }

    #[test]
    fn test_society_type_for_population() {
        let human = SpeciesTemplate::human();

        // Below minimum - no society type
        assert!(human.society_type_for_population(10).is_none());

        // Tribe range
        assert_eq!(human.society_type_for_population(50).unwrap().name, "Tribe");
        assert_eq!(
            human.society_type_for_population(250).unwrap().name,
            "Tribe"
        );
        assert_eq!(
            human.society_type_for_population(500).unwrap().name,
            "Chiefdom"
        ); // At boundary

        // Chiefdom range
        assert_eq!(
            human.society_type_for_population(1000).unwrap().name,
            "Chiefdom"
        );
        assert_eq!(
            human.society_type_for_population(10000).unwrap().name,
            "Nation"
        ); // At boundary

        // Nation range
        assert_eq!(
            human.society_type_for_population(50000).unwrap().name,
            "Nation"
        );
        assert_eq!(
            human.society_type_for_population(u32::MAX).unwrap().name,
            "Nation"
        );
    }

    #[test]
    fn test_society_types_government_types() {
        let human = SpeciesTemplate::human();

        assert_eq!(
            human.society_types[0].government_type,
            GovernmentType::Council
        );
        assert_eq!(
            human.society_types[1].government_type,
            GovernmentType::Hereditary
        );
        assert_eq!(
            human.society_types[2].government_type,
            GovernmentType::Varied
        );
    }

    // ------------------------------------------------------------------------
    // Trait Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_trait_modifiers() {
        let human = SpeciesTemplate::human();
        let adaptable = human.traits.iter().find(|t| t.id == "adaptable").unwrap();

        assert_eq!(adaptable.modifiers.growth_modifier, 0.1);
        assert_eq!(adaptable.modifiers.resource_efficiency, 0.1);
        assert_eq!(adaptable.modifiers.tech_speed, 0.05);
    }

    #[test]
    fn test_combined_trait_bonus() {
        let human = SpeciesTemplate::human();
        let bonus = human.trait_bonus();

        // Curious: discovery_bonus = 0.15, tech_speed = 0.2
        // Adaptable: resource_efficiency = 0.1, growth_modifier = 0.1, tech_speed = 0.05
        assert_eq!(bonus.discovery_bonus, 0.15);
        assert_eq!(bonus.tech_speed, 0.25);
        assert_eq!(bonus.growth_modifier, 0.1);
        assert_eq!(bonus.resource_efficiency, 0.1);
    }

    // ------------------------------------------------------------------------
    // Behavior Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_behavior_categories() {
        assert!(BehaviorCategory::from_str("expansion").is_some());
        assert!(BehaviorCategory::from_str("conflict").is_some());
        assert!(BehaviorCategory::from_str("diplomatic").is_some());
        assert!(BehaviorCategory::from_str("invalid").is_none());
    }

    #[test]
    fn test_behavior_action_weights() {
        let human = SpeciesTemplate::human();
        let exploratory = human
            .behaviors
            .iter()
            .find(|b| b.id == "exploratory")
            .unwrap();

        assert_eq!(exploratory.action_weights.get("explore"), Some(&0.4));
        assert_eq!(exploratory.action_weights.get("settle"), Some(&0.3));
        assert_eq!(exploratory.action_weights.get("trade"), Some(&0.2));
        assert_eq!(exploratory.action_weights.get("conquer"), Some(&0.1));
    }

    #[test]
    fn test_behavior_triggers() {
        let human = SpeciesTemplate::human();
        let exploratory = human
            .behaviors
            .iter()
            .find(|b| b.id == "exploratory")
            .unwrap();

        assert_eq!(exploratory.triggers.len(), 1);
        assert_eq!(exploratory.triggers[0].trigger_type, TriggerType::Random);
        assert_eq!(exploratory.triggers[0].threshold, 0.1);
    }

    #[test]
    fn test_trigger_type_parsing() {
        assert_eq!(
            TriggerType::from_str("overpopulation"),
            Some(TriggerType::Overpopulation)
        );
        assert_eq!(
            TriggerType::from_str("resource_scarcity"),
            Some(TriggerType::ResourceScarcity)
        );
        assert_eq!(
            TriggerType::from_str("threatened"),
            Some(TriggerType::Threatened)
        );
        assert_eq!(
            TriggerType::from_str("opportunity"),
            Some(TriggerType::Opportunity)
        );
        assert_eq!(TriggerType::from_str("random"), Some(TriggerType::Random));
        assert_eq!(TriggerType::from_str("invalid"), None);
    }

    // ------------------------------------------------------------------------
    // Validation Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_valid_human_template() {
        let human = SpeciesTemplate::human();
        assert!(human.validate().is_ok());
    }

    #[test]
    fn test_validation_empty_id() {
        let mut template = SpeciesTemplate::human();
        template.id = "".to_string();

        let result = template.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("ID cannot be empty"));
    }

    #[test]
    fn test_validation_empty_name() {
        let mut template = SpeciesTemplate::human();
        template.name = "".to_string();

        let result = template.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("name cannot be empty"));
    }

    #[test]
    fn test_validation_zero_reproduction_rate() {
        let mut template = SpeciesTemplate::human();
        template.stats.reproduction_rate = 0.0;

        let result = template.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Reproduction rate"));
    }

    #[test]
    fn test_validation_intelligence_out_of_range() {
        let mut template = SpeciesTemplate::human();
        template.stats.intelligence = 1.5;

        let result = template.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Intelligence"));
    }

    #[test]
    fn test_validation_no_society_types() {
        let mut template = SpeciesTemplate::human();
        template.society_types.clear();

        let result = template.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("society type"));
    }

    #[test]
    fn test_validation_society_types_order() {
        let mut template = SpeciesTemplate::human();
        // Reverse the order to violate ascending population requirement
        template.society_types = vec![
            SocietyType {
                id: "nation".to_string(),
                name: "Nation".to_string(),
                min_population: 10000,
                max_population: u32::MAX,
                government_type: GovernmentType::Varied,
                description: "".to_string(),
            },
            SocietyType {
                id: "tribe".to_string(),
                name: "Tribe".to_string(),
                min_population: 50,
                max_population: 500,
                government_type: GovernmentType::Council,
                description: "".to_string(),
            },
        ];

        let result = template.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("min population"));
    }

    #[test]
    fn test_validation_duplicate_trait_ids() {
        let mut template = SpeciesTemplate::human();
        template.traits.push(Trait {
            id: "adaptable".to_string(), // Duplicate
            name: "Another Adaptable".to_string(),
            description: "Test".to_string(),
            modifiers: TraitModifiers::default(),
        });

        let result = template.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Duplicate trait ID"));
    }

    #[test]
    fn test_validation_duplicate_behavior_ids() {
        let mut template = SpeciesTemplate::human();
        template.behaviors.push(Behavior {
            id: "exploratory".to_string(), // Duplicate
            name: "Another Exploratory".to_string(),
            category: BehaviorCategory::Expansion,
            action_weights: HashMap::new(),
            triggers: vec![],
        });

        let result = template.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Duplicate behavior ID"));
    }

    // ------------------------------------------------------------------------
    // YAML Loading Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_yaml_parsing() {
        let yaml = r#"
id: "test_species"
name: "Test Species"
plural: "Test Species"
traits:
  - id: "test_trait"
    name: "Test Trait"
    description: "A test trait"
    modifiers:
      discovery_bonus: 0.1
stats:
  reproduction_rate: 0.02
  life_expectancy: 60
  intelligence: 0.7
  aggression: 0.4
society_types:
  - id: "tribe"
    name: "Tribe"
    min_population: 50
    max_population: 500
    government_type: "council"
    description: "Small groups"
"#;

        let template = SpeciesTemplate::from_yaml(yaml);
        assert!(
            template.is_ok(),
            "Failed to parse YAML: {:?}",
            template.err()
        );
        let t = template.unwrap();
        assert_eq!(t.id, "test_species");
        assert_eq!(t.name, "Test Species");
        assert_eq!(t.traits.len(), 1);
        assert_eq!(t.traits[0].modifiers.discovery_bonus, 0.1);
    }

    #[test]
    fn test_yaml_loading_validation() {
        let yaml = r#"
id: ""
name: "Test"
plural: "Tests"
traits: []
stats:
  reproduction_rate: 0.02
society_types:
  - id: "tribe"
    name: "Tribe"
    min_population: 50
    max_population: 500
"#;

        let result = SpeciesTemplate::from_yaml(yaml);
        assert!(result.is_err());
    }

    #[test]
    fn test_default_for_species_template() {
        let default_template = SpeciesTemplate::default();
        assert_eq!(default_template.id, "human");
    }

    // ------------------------------------------------------------------------
    // Government Type Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_government_type_parsing() {
        assert_eq!(GovernmentType::from_str("council"), GovernmentType::Council);
        assert_eq!(
            GovernmentType::from_str("hereditary"),
            GovernmentType::Hereditary
        );
        assert_eq!(
            GovernmentType::from_str("elective"),
            GovernmentType::Elective
        );
        assert_eq!(
            GovernmentType::from_str("autocratic"),
            GovernmentType::Autocratic
        );
        assert_eq!(
            GovernmentType::from_str("democratic"),
            GovernmentType::Democratic
        );
        assert_eq!(
            GovernmentType::from_str("theocratic"),
            GovernmentType::Theocratic
        );
        assert_eq!(GovernmentType::from_str("unknown"), GovernmentType::Varied);
        assert_eq!(GovernmentType::from_str("COUNCIL"), GovernmentType::Council);
        // Case insensitive
    }

    // ------------------------------------------------------------------------
    // Trait Modifiers Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_trait_modifiers_default() {
        let modifiers = TraitModifiers::default();
        assert_eq!(modifiers.discovery_bonus, 0.0);
        assert_eq!(modifiers.growth_modifier, 0.0);
        assert_eq!(modifiers.resource_efficiency, 0.0);
        assert_eq!(modifiers.combat_strength, 0.0);
        assert_eq!(modifiers.tech_speed, 0.0);
        assert_eq!(modifiers.migration_willingness, 0.0);
    }

    #[test]
    fn test_serialization_roundtrip() {
        let human = SpeciesTemplate::human();
        let yaml = serde_yaml::to_string(&human).unwrap();
        let parsed: SpeciesTemplate = serde_yaml::from_str(&yaml).unwrap();

        assert_eq!(parsed.id, human.id);
        assert_eq!(parsed.name, human.name);
        assert_eq!(parsed.plural, human.plural);
        assert_eq!(parsed.traits.len(), human.traits.len());
        assert_eq!(parsed.stats.life_expectancy, human.stats.life_expectancy);
    }
}
