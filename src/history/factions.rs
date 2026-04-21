//! Faction system for World Factory
//!
//! Represents organized political entities with territory, goals, and influence.

use crate::history::beings::GovernmentType;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// A faction represents an organized political or cultural entity
/// with defined territory, goals, and influence in the world.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Faction {
    /// Unique identifier
    pub id: Uuid,

    /// Faction name
    pub name: String,

    /// Species that dominates this faction
    pub species: String,

    /// Type of government or organizational structure
    pub government_type: GovernmentType,

    /// Faction goals and objectives
    pub goals: Vec<String>,

    /// Influence rating (0.0-1.0) representing political/military power
    pub influence_rating: f64,

    /// Polygon IDs that make up this faction's territory
    pub territory: Vec<u32>,

    /// Available resources keyed by resource type
    #[serde(default)]
    pub resources: HashMap<String, f64>,

    /// Notable traits that define faction behavior
    #[serde(default)]
    pub traits: Vec<String>,

    /// Founding year
    pub founding_year: i32,

    /// Current ruler (figure ID) if any
    #[serde(default)]
    pub current_ruler: Option<Uuid>,

    /// Known rivals (faction IDs)
    #[serde(default)]
    pub rivals: Vec<Uuid>,
}

/// Validation errors for faction creation
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactionError {
    /// Territory list is empty
    EmptyTerritory,
    /// Name is empty
    EmptyName,
    /// Influence rating out of valid range
    InvalidInfluenceRating,
    /// Species name is empty
    EmptySpecies,
}

impl std::fmt::Display for FactionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FactionError::EmptyTerritory => write!(f, "territory cannot be empty"),
            FactionError::EmptyName => write!(f, "name cannot be empty"),
            FactionError::InvalidInfluenceRating => {
                write!(f, "influence_rating must be between 0.0 and 1.0")
            }
            FactionError::EmptySpecies => write!(f, "species cannot be empty"),
        }
    }
}

impl std::error::Error for FactionError {}

impl Faction {
    /// Create a new faction with validation
    ///
    /// # Arguments
    ///
    /// * `name` - Faction name
    /// * `species` - Species template name
    /// * `government_type` - Type of government
    /// * `goals` - Initial goals
    /// * `territory` - Initial territory (polygon IDs)
    /// * `founding_year` - Year the faction was founded
    ///
    /// # Errors
    ///
    /// Returns `FactionError` if validation fails
    pub fn new(
        name: String,
        species: String,
        government_type: GovernmentType,
        goals: Vec<String>,
        territory: Vec<u32>,
        founding_year: i32,
    ) -> Result<Self, FactionError> {
        // Validate name
        if name.trim().is_empty() {
            return Err(FactionError::EmptyName);
        }

        // Validate species
        if species.trim().is_empty() {
            return Err(FactionError::EmptySpecies);
        }

        // Validate territory
        if territory.is_empty() {
            return Err(FactionError::EmptyTerritory);
        }

        Ok(Self {
            id: Uuid::new_v4(),
            name,
            species,
            government_type,
            goals,
            influence_rating: 0.5,
            territory,
            resources: HashMap::new(),
            traits: Vec::new(),
            founding_year,
            current_ruler: None,
            rivals: Vec::new(),
        })
    }

    /// Create a faction with explicit influence rating
    ///
    /// # Errors
    ///
    /// Returns `FactionError` if validation fails
    pub fn with_influence(
        name: String,
        species: String,
        government_type: GovernmentType,
        goals: Vec<String>,
        territory: Vec<u32>,
        founding_year: i32,
        influence_rating: f64,
    ) -> Result<Self, FactionError> {
        if !(0.0..=1.0).contains(&influence_rating) {
            return Err(FactionError::InvalidInfluenceRating);
        }

        let mut faction = Self::new(
            name,
            species,
            government_type,
            goals,
            territory,
            founding_year,
        )?;
        faction.influence_rating = influence_rating;
        Ok(faction)
    }

    /// Get the size of the faction's territory
    pub fn territory_size(&self) -> usize {
        self.territory.len()
    }

    /// Check if a polygon is part of this faction's territory
    pub fn controls_polygon(&self, polygon_id: u32) -> bool {
        self.territory.contains(&polygon_id)
    }

    /// Add a polygon to the territory
    pub fn expand_territory(&mut self, polygon_id: u32) {
        if !self.territory.contains(&polygon_id) {
            self.territory.push(polygon_id);
        }
    }

    /// Remove a polygon from the territory
    pub fn lose_territory(&mut self, polygon_id: u32) {
        self.territory.retain(|&id| id != polygon_id);
    }

    /// Add a goal to the faction
    pub fn add_goal(&mut self, goal: String) {
        if !self.goals.contains(&goal) {
            self.goals.push(goal);
        }
    }

    /// Remove a goal from the faction
    pub fn remove_goal(&mut self, goal: &str) {
        self.goals.retain(|g| g != goal);
    }

    /// Add a trait to the faction
    pub fn add_trait(&mut self, trait_name: String) {
        if !self.traits.contains(&trait_name) {
            self.traits.push(trait_name);
        }
    }

    /// Add a rival faction
    pub fn add_rival(&mut self, faction_id: Uuid) {
        if !self.rivals.contains(&faction_id) {
            self.rivals.push(faction_id);
        }
    }

    /// Remove a rival faction
    pub fn remove_rival(&mut self, faction_id: &Uuid) {
        self.rivals.retain(|id| id != faction_id);
    }

    /// Set the current ruler
    pub fn set_ruler(&mut self, figure_id: Uuid) {
        self.current_ruler = Some(figure_id);
    }

    /// Clear the current ruler
    pub fn depose_ruler(&mut self) {
        self.current_ruler = None;
    }

    /// Add a resource
    pub fn add_resource(&mut self, resource_type: String, amount: f64) {
        *self.resources.entry(resource_type).or_insert(0.0) += amount;
    }

    /// Get a resource amount
    pub fn get_resource(&self, resource_type: &str) -> f64 {
        self.resources.get(resource_type).copied().unwrap_or(0.0)
    }

    /// Modify influence rating
    pub fn modify_influence(&mut self, delta: f64) {
        self.influence_rating = (self.influence_rating + delta).clamp(0.0, 1.0);
    }

    /// Check if this faction is a rival of another
    pub fn is_rival_of(&self, other_id: &Uuid) -> bool {
        self.rivals.contains(other_id)
    }
}

/// Calculate total territory size for a list of factions
pub fn calculate_total_territory(factions: &[Faction]) -> usize {
    factions.iter().map(|f| f.territory_size()).sum()
}

/// Find factions controlling a specific polygon
pub fn factions_controlling_polygon(factions: &[Faction], polygon_id: u32) -> Vec<&Faction> {
    factions
        .iter()
        .filter(|f| f.controls_polygon(polygon_id))
        .collect()
}

/// Get the most influential faction among those controlling a polygon
pub fn dominant_faction_at_polygon(factions: &[Faction], polygon_id: u32) -> Option<&Faction> {
    factions_controlling_polygon(factions, polygon_id)
        .into_iter()
        .max_by(|a, b| {
            a.influence_rating
                .partial_cmp(&b.influence_rating)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_faction() {
        let territory = vec![0, 1, 2, 3];
        let faction = Faction::new(
            "Kingdom of Tests".to_string(),
            "Human".to_string(),
            GovernmentType::Hereditary,
            vec!["Expand territory".to_string()],
            territory,
            100,
        );

        assert!(faction.is_ok());
        let faction = faction.unwrap();
        assert_eq!(faction.name, "Kingdom of Tests");
        assert_eq!(faction.species, "Human");
        assert_eq!(faction.territory.len(), 4);
        assert_eq!(faction.influence_rating, 0.5);
    }

    #[test]
    fn test_create_faction_empty_name() {
        let result = Faction::new(
            "".to_string(),
            "Human".to_string(),
            GovernmentType::Council,
            vec![],
            vec![0],
            100,
        );

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), FactionError::EmptyName);
    }

    #[test]
    fn test_create_faction_empty_territory() {
        let result = Faction::new(
            "Test Faction".to_string(),
            "Human".to_string(),
            GovernmentType::Elective,
            vec![],
            vec![],
            100,
        );

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), FactionError::EmptyTerritory);
    }

    #[test]
    fn test_create_faction_invalid_influence() {
        let result = Faction::with_influence(
            "Test Faction".to_string(),
            "Human".to_string(),
            GovernmentType::Autocratic,
            vec![],
            vec![0],
            100,
            1.5,
        );

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), FactionError::InvalidInfluenceRating);
    }

    #[test]
    fn test_expand_territory() {
        let mut faction = Faction::new(
            "Test Faction".to_string(),
            "Human".to_string(),
            GovernmentType::Council,
            vec![],
            vec![0],
            100,
        )
        .unwrap();

        faction.expand_territory(1);
        faction.expand_territory(2);

        assert_eq!(faction.territory_size(), 3);
        assert!(faction.controls_polygon(2));
    }

    #[test]
    fn test_add_resources() {
        let mut faction = Faction::new(
            "Test Faction".to_string(),
            "Human".to_string(),
            GovernmentType::Theocratic,
            vec![],
            vec![0],
            100,
        )
        .unwrap();

        faction.add_resource("gold".to_string(), 100.0);
        faction.add_resource("gold".to_string(), 50.0);

        assert_eq!(faction.get_resource("gold"), 150.0);
        assert_eq!(faction.get_resource("iron"), 0.0);
    }

    #[test]
    fn test_influence_modification() {
        let mut faction = Faction::new(
            "Test Faction".to_string(),
            "Human".to_string(),
            GovernmentType::Democratic,
            vec![],
            vec![0],
            100,
        )
        .unwrap();

        faction.modify_influence(0.2);
        assert!((faction.influence_rating - 0.7).abs() < 1e-6);

        faction.modify_influence(-0.5);
        assert!((faction.influence_rating - 0.2).abs() < 1e-6);

        // Clamp at 0
        faction.modify_influence(-1.0);
        assert!((faction.influence_rating - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_rivals() {
        let mut faction = Faction::new(
            "Faction A".to_string(),
            "Human".to_string(),
            GovernmentType::Autocratic,
            vec![],
            vec![0],
            100,
        )
        .unwrap();

        let rival_id = Uuid::new_v4();
        faction.add_rival(rival_id);

        assert!(faction.is_rival_of(&rival_id));
        assert!(!faction.is_rival_of(&Uuid::new_v4()));
    }

    #[test]
    fn test_ruler() {
        let mut faction = Faction::new(
            "Test Faction".to_string(),
            "Human".to_string(),
            GovernmentType::Autocratic,
            vec![],
            vec![0],
            100,
        )
        .unwrap();

        let ruler_id = Uuid::new_v4();
        faction.set_ruler(ruler_id);
        assert_eq!(faction.current_ruler, Some(ruler_id));

        faction.depose_ruler();
        assert_eq!(faction.current_ruler, None);
    }
}
