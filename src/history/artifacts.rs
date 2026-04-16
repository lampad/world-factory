//! Historical artifacts
//!
//! Rare and powerful items that can affect the world.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A historical artifact
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    /// Unique identifier
    pub id: Uuid,

    /// Artifact name
    pub name: String,

    /// Artifact type
    pub artifact_type: ArtifactType,

    /// Era when created (year)
    pub created_year: i32,

    /// Who created it (figure ID)
    #[serde(default)]
    pub creator_id: Option<Uuid>,

    /// Society that owns it
    #[serde(default)]
    pub owning_society_id: Option<Uuid>,

    /// Current location (polygon ID)
    #[serde(default)]
    pub location_id: Option<u32>,

    /// Power level (0.0 - 1.0)
    #[serde(default)]
    pub power: f64,

    /// Has it been activated?
    #[serde(default)]
    pub was_activated: bool,

    /// Last activation year
    #[serde(default)]
    pub last_activation_year: i32,

    /// Number of activations
    #[serde(default)]
    pub activation_count: u32,

    /// Description
    #[serde(default)]
    pub description: String,

    /// Effects when activated
    #[serde(default)]
    pub effects: Vec<ArtifactEffect>,
}

/// Type of artifact
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactType {
    /// Weapon of great power
    Weapon,
    /// Defensive artifact
    Armor,
    /// Magical crown
    Crown,
    /// Religious artifact
    Relic,
    /// Book or knowledge artifact
    Tome,
    /// Tool or device
    Device,
    /// Structural (buildings, monuments)
    Structure,
}

/// Effect of an artifact
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactEffect {
    /// Effect type
    pub effect_type: ArtifactEffectType,

    /// Description
    pub description: String,

    /// Magnitude (0.0 - 1.0)
    pub magnitude: f64,

    /// Area of effect (polygon IDs)
    #[serde(default)]
    pub affected_area: Vec<u32>,
}

/// Type of artifact effect
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactEffectType {
    /// Terrain destruction
    TerrainDestruction,
    /// Population devastation
    PopulationDevastation,
    /// Technology boost
    TechnologyBoost,
    /// Climate change
    ClimateChange,
    /// Political upheaval
    PoliticalUpheaval,
    /// Resource creation/destruction
    ResourceChange,
    /// Territory modification
    TerritoryChange,
}

impl Artifact {
    /// Create a new artifact
    pub fn new(name: String, artifact_type: ArtifactType, created_year: i32) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            artifact_type,
            created_year,
            creator_id: None,
            owning_society_id: None,
            location_id: None,
            power: 0.5,
            was_activated: false,
            last_activation_year: 0,
            activation_count: 0,
            description: String::new(),
            effects: Vec::new(),
        }
    }

    /// Check if can be activated
    pub fn can_activate(&self, current_year: i32) -> bool {
        // Can only activate once per century
        if self.was_activated && self.last_activation_year > current_year - 100 {
            return false;
        }
        true
    }

    /// Activate the artifact
    pub fn activate(&mut self, year: i32) -> bool {
        if !self.can_activate(year) {
            return false;
        }

        self.was_activated = true;
        self.last_activation_year = year;
        self.activation_count += 1;
        true
    }

    /// Check if artifact is cataclysmic
    pub fn is_cataclysmic(&self) -> bool {
        self.power > 0.8 && self.effects.iter().any(|e| {
            matches!(
                e.effect_type,
                ArtifactEffectType::TerrainDestruction
                    | ArtifactEffectType::PopulationDevastation
                    | ArtifactEffectType::ClimateChange
            )
        })
    }
}

/// Creation requirements for artifacts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactCreationRequirements {
    /// Required resources present
    pub required_resources: Vec<String>,

    /// Minimum population in area
    pub min_population: u32,

    /// Required technology level
    pub min_technology: f64,

    /// Probability modifier
    pub probability_modifier: f64,
}

impl Default for ArtifactCreationRequirements {
    fn default() -> Self {
        Self {
            required_resources: vec![],
            min_population: 1000,
            min_technology: 0.5,
            probability_modifier: 0.001,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_artifact_creation() {
        let artifact = Artifact::new(
            "Sword of Damocles".to_string(),
            ArtifactType::Weapon,
            -500,
        );

        assert_eq!(artifact.activation_count, 0);
        assert!(!artifact.was_activated);
    }

    #[test]
    fn test_artifact_activation() {
        let mut artifact = Artifact::new(
            "Ring of Power".to_string(),
            ArtifactType::Relic,
            -1000,
        );

        // First activation should work
        assert!(artifact.can_activate(0));
        assert!(artifact.activate(0));
        assert!(artifact.was_activated);
        assert_eq!(artifact.activation_count, 1);

        // Can't activate again too soon
        assert!(!artifact.can_activate(50));

        // Can activate after 100 years
        assert!(artifact.can_activate(101));
    }

    #[test]
    fn test_cataclysmic() {
        let mut artifact = Artifact::new(
            "Worldender".to_string(),
            ArtifactType::Device,
            -2000,
        );
        artifact.power = 0.95;
        artifact.effects.push(ArtifactEffect {
            effect_type: ArtifactEffectType::TerrainDestruction,
            description: "Destroys entire mountain ranges".to_string(),
            magnitude: 1.0,
            affected_area: vec![],
        });

        assert!(artifact.is_cataclysmic());
    }
}
