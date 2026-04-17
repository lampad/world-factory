//! Historical events
//!
//! Events that shape the world's history.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A historical event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalEvent {
    /// Unique identifier
    pub id: Uuid,

    /// Event type
    pub event_type: EventType,

    /// Year the event occurred
    pub year: i32,

    /// Brief description
    pub description: String,

    /// Detailed description (narrative text)
    #[serde(default)]
    pub narrative: String,

    /// Location (polygon ID or region)
    #[serde(default)]
    pub location_id: Option<u32>,

    /// Participants (society/figure IDs)
    #[serde(default)]
    pub participants: Vec<Participant>,

    /// Effects of the event
    #[serde(default)]
    pub effects: Vec<EventEffect>,

    /// Is this a significant historical event?
    #[serde(default)]
    pub is_significant: bool,
}

/// Type of historical event
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    /// A new settlement was founded
    SettlementFounded,
    /// A settlement was abandoned or destroyed
    SettlementDestroyed,
    /// A war began
    WarDeclared,
    /// A war ended
    WarEnded,
    /// A battle occurred
    Battle,
    /// Population migration
    Migration,
    /// Disease/plague outbreak
    Plague,
    /// Discovery of resources or knowledge
    Discovery,
    /// Cultural shift
    CulturalShift,
    /// Technology breakthrough
    TechnologyAdvance,
    /// An artifact was created
    ArtifactCreated,
    /// An artifact was activated
    ArtifactActivated,
    /// Natural disaster occurred
    NaturalDisaster,
    /// Treaty or alliance formed
    Treaty,
    /// Trade route established
    TradeRoute,
}

impl EventType {
    /// Get display name
    pub fn name(&self) -> &'static str {
        match self {
            EventType::SettlementFounded => "Settlement Founded",
            EventType::SettlementDestroyed => "Settlement Destroyed",
            EventType::WarDeclared => "War Declared",
            EventType::WarEnded => "War Ended",
            EventType::Battle => "Battle",
            EventType::Migration => "Migration",
            EventType::Plague => "Plague",
            EventType::Discovery => "Discovery",
            EventType::CulturalShift => "Cultural Shift",
            EventType::TechnologyAdvance => "Technology Advance",
            EventType::ArtifactCreated => "Artifact Created",
            EventType::ArtifactActivated => "Artifact Activated",
            EventType::NaturalDisaster => "Natural Disaster",
            EventType::Treaty => "Treaty Signed",
            EventType::TradeRoute => "Trade Route",
        }
    }

    /// Base probability per year (simplified)
    pub fn base_probability(&self) -> f64 {
        match self {
            EventType::SettlementFounded => 0.05,
            EventType::SettlementDestroyed => 0.02,
            EventType::WarDeclared => 0.01,
            EventType::WarEnded => 0.01,
            EventType::Battle => 0.05,
            EventType::Migration => 0.03,
            EventType::Plague => 0.02,
            EventType::Discovery => 0.04,
            EventType::CulturalShift => 0.02,
            EventType::TechnologyAdvance => 0.01,
            EventType::ArtifactCreated => 0.001,
            EventType::ArtifactActivated => 0.0001,
            EventType::NaturalDisaster => 0.03,
            EventType::Treaty => 0.01,
            EventType::TradeRoute => 0.02,
        }
    }

    /// Is this event type significant for history?
    pub fn is_significant(&self) -> bool {
        matches!(
            self,
            EventType::SettlementFounded
                | EventType::WarDeclared
                | EventType::Battle
                | EventType::ArtifactCreated
                | EventType::ArtifactActivated
                | EventType::TechnologyAdvance
        )
    }
}

/// A participant in an event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Participant {
    /// Participant type
    pub participant_type: ParticipantType,

    /// ID of the participant
    pub id: Uuid,

    /// Role in event
    #[serde(default)]
    pub role: String,
}

/// Type of participant
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticipantType {
    Society,
    Figure,
    Faction,
}

/// An effect of an event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEffect {
    /// Effect type
    pub effect_type: EffectType,

    /// Description of effect
    pub description: String,

    /// Affected entity ID
    #[serde(default)]
    pub target_id: Option<Uuid>,

    /// Numeric value (if applicable)
    #[serde(default)]
    pub value: f64,
}

/// Type of effect
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectType {
    /// Population changed
    PopulationChange,
    /// Territory changed
    TerritoryChange,
    /// Technology changed
    TechnologyChange,
    /// Relationship changed
    RelationshipChange,
    /// Resource discovered
    ResourceDiscovered,
    /// Artifact found
    ArtifactFound,
    /// Terrain changed
    TerrainChange,
}

impl HistoricalEvent {
    /// Create a new event
    pub fn new(event_type: EventType, year: i32, description: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            event_type,
            year,
            description,
            narrative: String::new(),
            location_id: None,
            participants: Vec::new(),
            effects: Vec::new(),
            is_significant: event_type.is_significant(),
        }
    }

    /// Add a participant
    pub fn add_participant(&mut self, participant_type: ParticipantType, id: Uuid, role: &str) {
        self.participants.push(Participant {
            participant_type,
            id,
            role: role.to_string(),
        });
    }

    /// Add an effect
    pub fn add_effect(&mut self, effect_type: EffectType, description: String, value: f64) {
        self.effects.push(EventEffect {
            effect_type,
            description,
            target_id: None,
            value,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_creation() {
        let event = HistoricalEvent::new(
            EventType::SettlementFounded,
            100,
            "The city of Rome was founded".to_string(),
        );

        assert_eq!(event.year, 100);
        assert!(event.is_significant);
    }

    #[test]
    fn test_event_probabilities() {
        // Common events should have higher probability
        assert!(
            EventType::SettlementFounded.base_probability()
                > EventType::ArtifactActivated.base_probability()
        );
    }
}
