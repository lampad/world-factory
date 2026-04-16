//! Historical figures
//!
//! Notable individuals that shaped the world's history.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A historical figure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalFigure {
    /// Unique identifier
    pub id: Uuid,

    /// Name
    pub name: String,

    /// Species
    pub species: String,

    /// Birth year (negative = BC)
    pub birth_year: i32,

    /// Death year (negative = BC, 0 = still alive)
    #[serde(default)]
    pub death_year: i32,

    /// Titles held
    #[serde(default)]
    pub titles: Vec<String>,

    /// Society ID they belonged to
    #[serde(default)]
    pub society_id: Option<Uuid>,

    /// Deeds/accomplishments
    #[serde(default)]
    pub deeds: Vec<Deed>,

    /// Biography (generated narrative)
    #[serde(default)]
    pub biography: String,

    /// Impact score (0-100)
    #[serde(default)]
    pub impact_score: u32,

    /// Personality traits
    #[serde(default)]
    pub traits: Vec<String>,
}

/// A deed or accomplishment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deed {
    /// Deed type
    pub deed_type: DeedType,

    /// Name/description
    pub name: String,

    /// Year performed
    pub year: i32,

    /// Location (polygon ID)
    #[serde(default)]
    pub location_id: Option<u32>,

    /// Impact magnitude (0.0 - 1.0)
    #[serde(default)]
    pub impact: f64,
}

/// Type of deed
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeedType {
    FoundedCity,
    DestroyedCity,
    WonBattle,
    LostBattle,
    DiscoveredResource,
    DiscoveredArtifact,
    CreatedArtifact,
    ActivatedArtifact,
    UnitedPeople,
    SplitPeople,
    BuiltWonder,
    LedMigration,
    SignedTreaty,
    BrokeTreaty,
}

impl DeedType {
    /// Display name
    pub fn name(&self) -> &'static str {
        match self {
            DeedType::FoundedCity => "Founded City",
            DeedType::DestroyedCity => "Destroyed City",
            DeedType::WonBattle => "Won Battle",
            DeedType::LostBattle => "Lost Battle",
            DeedType::DiscoveredResource => "Discovered Resource",
            DeedType::DiscoveredArtifact => "Discovered Artifact",
            DeedType::CreatedArtifact => "Created Artifact",
            DeedType::ActivatedArtifact => "Activated Artifact",
            DeedType::UnitedPeople => "United People",
            DeedType::SplitPeople => "Split People",
            DeedType::BuiltWonder => "Built Wonder",
            DeedType::LedMigration => "Led Migration",
            DeedType::SignedTreaty => "Signed Treaty",
            DeedType::BrokeTreaty => "Broke Treaty",
        }
    }

    /// Impact magnitude (base value)
    pub fn base_impact(&self) -> f64 {
        match self {
            DeedType::FoundedCity => 0.8,
            DeedType::DestroyedCity => 0.85,
            DeedType::WonBattle => 0.6,
            DeedType::LostBattle => 0.3,
            DeedType::DiscoveredResource => 0.4,
            DeedType::DiscoveredArtifact => 0.7,
            DeedType::CreatedArtifact => 0.9,
            DeedType::ActivatedArtifact => 1.0,
            DeedType::UnitedPeople => 0.9,
            DeedType::SplitPeople => 0.7,
            DeedType::BuiltWonder => 0.95,
            DeedType::LedMigration => 0.5,
            DeedType::SignedTreaty => 0.5,
            DeedType::BrokeTreaty => 0.4,
        }
    }
}

impl HistoricalFigure {
    /// Create a new figure
    pub fn new(name: String, species: String, birth_year: i32) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            species,
            birth_year,
            death_year: 0,
            titles: Vec::new(),
            society_id: None,
            deeds: Vec::new(),
            biography: String::new(),
            impact_score: 0,
            traits: Vec::new(),
        }
    }

    /// Add a deed
    pub fn add_deed(&mut self, deed_type: DeedType, name: String, year: i32) {
        let impact = deed_type.base_impact();
        self.deeds.push(Deed {
            deed_type,
            name,
            year,
            location_id: None,
            impact,
        });
        self.recalculate_impact();
    }

    /// Recalculate impact score based on deeds
    pub fn recalculate_impact(&mut self) {
        if self.deeds.is_empty() {
            self.impact_score = 0;
            return;
        }

        // Impact is weighted sum of deed impacts
        let total: f64 = self.deeds.iter().map(|d| d.impact).sum();
        let avg = total / self.deeds.len() as f64;

        // Scale to 0-100, with some bonus for diversity
        let diversity_bonus = (self.deeds.len() as f64 * 2.0).min(20.0);
        self.impact_score = ((avg * 60.0) as u32 + diversity_bonus as u32).min(100);
    }

    /// Add a title
    pub fn add_title(&mut self, title: &str) {
        if !self.titles.contains(&title.to_string()) {
            self.titles.push(title.to_string());
        }
    }

    /// Check if still alive in a given year
    pub fn is_alive_in(&self, year: i32) -> bool {
        if self.death_year == 0 {
            return year >= self.birth_year;
        }
        year >= self.birth_year && year < self.death_year
    }

    /// Lifespan in years
    pub fn lifespan(&self) -> u32 {
        if self.death_year == 0 {
            0
        } else {
            (self.death_year - self.birth_year) as u32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_figure_creation() {
        let mut figure = HistoricalFigure::new(
            "Genghis Khan".to_string(),
            "human".to_string(),
            1162,
        );
        figure.add_title("Khan");
        figure.add_title("Great");

        assert_eq!(figure.birth_year, 1162);
        assert!(figure.titles.contains(&"Khan".to_string()));
    }

    #[test]
    fn test_impact_calculation() {
        let mut figure = HistoricalFigure::new(
            "Alexander".to_string(),
            "human".to_string(),
            -356,
        );
        figure.add_deed(DeedType::FoundedCity, "Alexandria".to_string(), -332);
        figure.add_deed(DeedType::WonBattle, "Battle of Gaugamela".to_string(), -331);

        // Impact should be calculated
        assert!(figure.impact_score > 0);
        assert!(figure.impact_score <= 100);
    }

    #[test]
    fn test_is_alive() {
        let figure = HistoricalFigure::new(
            "Test".to_string(),
            "human".to_string(),
            100,
        );

        assert!(figure.is_alive_in(150));
        assert!(!figure.is_alive_in(50));
    }
}
