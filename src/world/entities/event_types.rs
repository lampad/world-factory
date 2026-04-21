//! Event type definitions with probabilities and modifiers
//!
//! Defines all event types, their base probabilities, world-state modifiers,
//! and effect application logic for the event generation system.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Type of historical event
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
    /// Famine/starvation event
    Famine,
    /// Revolution/uprising
    Revolution,
    /// Alliance broken
    AllianceBroken,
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
            EventType::Famine => "Famine",
            EventType::Revolution => "Revolution",
            EventType::AllianceBroken => "Alliance Broken",
        }
    }

    /// Base probability per year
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
            EventType::Famine => 0.015,
            EventType::Revolution => 0.008,
            EventType::AllianceBroken => 0.005,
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
                | EventType::Revolution
        )
    }

    /// Get the category of this event type
    pub fn category(&self) -> EventCategory {
        match self {
            EventType::SettlementFounded | EventType::SettlementDestroyed => {
                EventCategory::Settlement
            }
            EventType::WarDeclared | EventType::WarEnded | EventType::Battle
            | EventType::Revolution => EventCategory::Conflict,
            EventType::Migration => EventCategory::Movement,
            EventType::Plague | EventType::Famine => EventCategory::Population,
            EventType::Discovery | EventType::TechnologyAdvance => {
                EventCategory::Knowledge
            }
            EventType::CulturalShift => EventCategory::Culture,
            EventType::ArtifactCreated | EventType::ArtifactActivated => {
                EventCategory::Artifact
            }
            EventType::NaturalDisaster => EventCategory::Natural,
            EventType::Treaty | EventType::AllianceBroken => EventCategory::Diplomatic,
            EventType::TradeRoute => EventCategory::Economic,
        }
    }

    /// Get modifier keys relevant to this event type
    pub fn relevant_modifiers(&self) -> Vec<&'static str> {
        match self {
            EventType::SettlementFounded => vec!["population_pressure", "resources"],
            EventType::SettlementDestroyed => vec!["conflicts", "disasters"],
            EventType::WarDeclared => vec!["border_tension", "resources", "population_pressure"],
            EventType::WarEnded => vec!["conflicts"],
            EventType::Battle => vec!["conflicts", "border_tension"],
            EventType::Migration => vec!["population_pressure", "resources", "climate"],
            EventType::Plague => vec!["settlement_density", "trade"],
            EventType::Discovery => vec!["technology",