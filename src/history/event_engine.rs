//! Event generation and logging system
//!
//! Handles event probability calculations, effect application,
//! and append-only event log management.

use crate::history::events::{EffectType, EventEffect, EventType, HistoricalEvent, ParticipantType};
use crate::history::societies::Society;
use crate::world::entities::Biome;
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// World state context for event probability calculations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventProbabilityContext {
    /// Total population across all societies
    pub total_population: u32,

    /// Number of active societies
    pub society_count: usize,

    /// Average population density per polygon
    pub population_density: f64,


    /// Average resource competition index (0.0 - 1.0)
    pub resource_competition: f64,

    /// Total border length between societies (number of adjacent different-society polygons)
    pub total_border_length: usize,


    /// Number of ongoing wars
    pub ongoing_wars: usize,

    /// Disaster frequency modifier from config
    pub disaster_frequency: f64,

    /// Time since last major event (years)
    pub years_since_last_major: i32,

    /// Average technology level (0.0 - 1.0)
    pub technology_level: f64,

    /// Number of settlements
    pub settlement_count: usize,

    /// Is a war currently active?
    #[serde(default)]
    pub war_active: bool,
}

impl Default for EventProbabilityContext {
    fn default() -> Self {
        Self {
            total_population: 0,
            society_count: 0,
            population_density: 0.0,
            resource_competition: 0.5,
            total_border_length: 0,
            ongoing_wars: 0,
            disaster_frequency: 1.0,
            years_since_last_major: 0,
            technology_level: 0.3,
            settlement_count: 0,
            war_active: false,
        }
    }
}

impl EventProbabilityContext {
    /// Create context from world state
    pub fn from_world_state(
        total_population: u32,
        settlement_count: usize,
        society_count: usize,
        total_border_length: usize,
        ongoing_wars: usize,
        technology_level: f64,
        disaster_frequency: f64,
    ) -> Self {
        let total_polygons = 1024; // Approximate for 32x32
        Self {
            total_population,
            settlement_count,
            society_count,
            population_density: total_population as f64 / total_polygons as f64,
            resource_competition: (society_count as f64 * 0.1).min(1.0),
            total_border_length,
            ongoing_wars,
            disaster_frequency,
            years_since_last_major: 0,
            technology_level,
            war_active: ongoing_wars > 0,
        }
    }
}

impl EventType {
    /// Calculate adjusted probability based on world context
    pub fn calculate_probability(&self, context: &EventProbabilityContext) -> f64 {
        let base = self.base_probability();

        match self {
            EventType::SettlementFounded => {
                // Higher probability with more population and settlements
                let pop_factor = (context.total_population as f64 / 1000.0).min(2.0);
                base * (1.0 + pop_factor * 0.5)
            }

            EventType::SettlementDestroyed => {
                // Higher when population density is high or after disasters
                let density_factor = (context.population_density * 2.0).min(1.5);
                let disaster_factor = context.disaster_frequency;
                base * (density_factor + disaster_factor * 0.5)
            }

            EventType::WarDeclared => {
                // Higher with border length, resource competition, and no active war
                if context.war_active {
                    return base * 0.1; // Hard to start new war during active war
                }
                let border_factor = (context.total_border_length as f64 / 10.0).min(3.0);
                let resource_factor = 1.0 + context.resource_competition;
                base * border_factor * resource_factor
            }

            EventType::WarEnded => {
                // Only if war is active
                if context.war_active {
                    base * 2.0
                } else {
                    0.0
                }
            }

            EventType::Battle => {
                // Much higher during active wars
                if context.war_active {
                    base * 5.0
                } else {
                    base * 0.5
                }
            }

            EventType::Migration => {
                // Higher with population pressure or after disasters
                let pressure = (context.population_density * 1.5).min(2.0);
                let disaster_factor = context.disaster_frequency;
                base * (pressure + disaster_factor * 0.3)
            }

            EventType::Plague => {
                // Higher with high population density
                let density_factor = (context.population_density * 3.0).min(2.0);
                base * density_factor
            }

            EventType::Discovery => {
                // Higher with more settlements
                let settlement_factor = (context.settlement_count as f64 / 10.0).min(3.0);
                base * settlement_factor
            }

            EventType::CulturalShift => {
                // Probability increases over time
                let time_factor = (context.years_since_last_major as f64 / 100.0).min(2.0);
                base * (1.0 + time_factor)
            }

            EventType::TechnologyAdvance => {
                // Higher with technology level (compounding innovation)
                let tech_factor = context.technology_level * 2.0;
                base * tech_factor
            }

            EventType::ArtifactCreated => {
                // Much lower - requires specific conditions
                if context.technology_level > 0.5 && context.settlement_count > 5 {
                    base * 10.0
                } else {
                    base
                }
            }

            EventType::ArtifactActivated => {
                // Extremely rare
                base
            }

            EventType::NaturalDisaster => {
                // Directly scaled by disaster frequency
                base * context.disaster_frequency
            }

            EventType::Treaty => {
                // More likely during active wars
                if context.war_active {
                    base * 3.0
                } else {
                    base * 0.5
                }
            }

            EventType::TradeRoute => {
                // Higher with more societies
                let society_factor = (context.society_count as f64 / 3.0).min(2.0);
                base * society_factor
            }
        }
    }
}


// This file will contain the EventLog and EventGenerator implementations
