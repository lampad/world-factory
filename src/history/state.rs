//! History state management
//!
//! Container for all historical data (events, figures, settlements, artifacts).

use crate::history::{Artifact, HistoricalEvent, HistoricalFigure, Settlement};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// All historical data for a world
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HistoryState {
    /// All historical events (chronologically sorted)
    #[serde(default)]
    pub events: Vec<HistoricalEvent>,

    /// Historical figures
    #[serde(default)]
    pub figures: Vec<HistoricalFigure>,

    /// All settlements
    #[serde(default)]
    pub settlements: Vec<Settlement>,

    /// All artifacts
    #[serde(default)]
    pub artifacts: Vec<Artifact>,

    /// Index: event year -> event indices
    #[serde(skip)]
    events_by_year: HashMap<i32, Vec<usize>>,

    /// Index: figure society -> figure indices
    #[serde(skip)]
    figures_by_society: HashMap<Uuid, Vec<usize>>,
}

impl HistoryState {
    /// Create new empty history state
    pub fn new() -> Self {
        Self::default()
    }

    // ========================================================================
    // Event Operations
    // ========================================================================

    /// Add an event
    pub fn add_event(&mut self, event: HistoricalEvent) {
        let _idx = self.events.len();
        self.events.push(event);
        self.rebuild_event_index();
    }

    /// Get all events
    pub fn events(&self) -> &[HistoricalEvent] {
        &self.events
    }

    /// Get events count
    pub fn events_count(&self) -> usize {
        self.events.len()
    }

    /// Get events by year range
    pub fn events_in_range(&self, start_year: i32, end_year: i32) -> Vec<&HistoricalEvent> {
        self.events
            .iter()
            .filter(|e| e.year >= start_year && e.year <= end_year)
            .collect()
    }

    /// Get paginated events
    pub fn events_paginated(&self, page: u32, page_size: u32) -> Vec<&HistoricalEvent> {
        let start = ((page.saturating_sub(1)) * page_size) as usize;
        let end = (start + page_size as usize).min(self.events.len());

        if start >= self.events.len() {
            return Vec::new();
        }

        self.events[start..end].iter().collect()
    }

    /// Get total pages for events
    pub fn events_pages(&self, page_size: u32) -> u32 {
        ((self.events.len() + page_size as usize - 1) / page_size as usize) as u32
    }

    /// Get significant events only
    pub fn significant_events(&self) -> Vec<&HistoricalEvent> {
        self.events.iter().filter(|e| e.is_significant).collect()
    }

    /// Get events at a specific location
    pub fn events_at_location(&self, location_id: u32) -> Vec<&HistoricalEvent> {
        self.events
            .iter()
            .filter(|e| e.location_id == Some(location_id))
            .collect()
    }

    /// Rebuild event year index
    fn rebuild_event_index(&mut self) {
        self.events_by_year.clear();
        for (idx, event) in self.events.iter().enumerate() {
            self.events_by_year.entry(event.year).or_default().push(idx);
        }
    }

    // ========================================================================
    // Figure Operations
    // ========================================================================

    /// Add a figure
    pub fn add_figure(&mut self, figure: HistoricalFigure) {
        if let Some(society_id) = figure.society_id {
            if let Some(indices) = self.figures_by_society.get_mut(&society_id) {
                indices.push(self.figures.len());
            } else {
                self.figures_by_society
                    .insert(society_id, vec![self.figures.len()]);
            }
        }
        self.figures.push(figure);
    }

    /// Get all figures
    pub fn figures(&self) -> &[HistoricalFigure] {
        &self.figures
    }

    /// Get figures count
    pub fn figures_count(&self) -> usize {
        self.figures.len()
    }

    /// Get figures by society
    pub fn figures_by_society(&self, society_id: Uuid) -> Vec<&HistoricalFigure> {
        self.figures_by_society
            .get(&society_id)
            .map(|indices| {
                indices
                    .iter()
                    .filter_map(|&i| self.figures.get(i))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get figures sorted by impact score (descending)
    pub fn notable_figures(&self, limit: usize) -> Vec<HistoricalFigure> {
        let mut sorted = self.figures.clone();
        sorted.sort_by(|a, b| b.impact_score.cmp(&a.impact_score));
        sorted.into_iter().take(limit).collect()
    }

    /// Get figures alive in a given year
    pub fn figures_alive_in(&self, year: i32) -> Vec<&HistoricalFigure> {
        self.figures
            .iter()
            .filter(|f| f.is_alive_in(year))
            .collect()
    }

    // ========================================================================
    // Settlement Operations
    // ========================================================================

    /// Add a settlement
    pub fn add_settlement(&mut self, settlement: Settlement) {
        self.settlements.push(settlement);
    }

    /// Get all settlements
    pub fn settlements(&self) -> &[Settlement] {
        &self.settlements
    }

    /// Get settlements count
    pub fn settlements_count(&self) -> usize {
        self.settlements.len()
    }

    /// Get total population across all settlements
    pub fn total_population(&self) -> u32 {
        self.settlements.iter().map(|s| s.population).sum()
    }

    /// Get settlements at a location
    pub fn settlements_at_location(&self, location_id: u32) -> Vec<&Settlement> {
        self.settlements
            .iter()
            .filter(|s| s.location == location_id)
            .collect()
    }

    // ========================================================================
    // Artifact Operations
    // ========================================================================

    /// Add an artifact
    pub fn add_artifact(&mut self, artifact: Artifact) {
        self.artifacts.push(artifact);
    }

    /// Get all artifacts
    pub fn artifacts(&self) -> &[Artifact] {
        &self.artifacts
    }

    /// Get artifacts count
    pub fn artifacts_count(&self) -> usize {
        self.artifacts.len()
    }

    /// Get cataclysmic artifacts
    pub fn cataclysmic_artifacts(&self) -> Vec<&Artifact> {
        self.artifacts
            .iter()
            .filter(|a| a.is_cataclysmic())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::artifacts::{Artifact, ArtifactEffect, ArtifactEffectType, ArtifactType};
    use crate::history::events::EventType;
    use crate::history::figures::DeedType;
    use uuid::Uuid;

    #[test]
    fn test_history_state_empty() {
        let state = HistoryState::new();
        assert_eq!(state.events_count(), 0);
        assert_eq!(state.figures_count(), 0);
        assert_eq!(state.settlements_count(), 0);
        assert_eq!(state.artifacts_count(), 0);
    }

    #[test]
    fn test_add_and_retrieve_events() {
        let mut state = HistoryState::new();

        state.add_event(HistoricalEvent::new(
            EventType::SettlementFounded,
            100,
            "Event 1".to_string(),
        ));
        state.add_event(HistoricalEvent::new(
            EventType::Battle,
            200,
            "Event 2".to_string(),
        ));

        assert_eq!(state.events_count(), 2);

        let events_in_range = state.events_in_range(50, 150);
        assert_eq!(events_in_range.len(), 1);
        assert_eq!(events_in_range[0].year, 100);
    }

    #[test]
    fn test_paginated_events() {
        let mut state = HistoryState::new();

        for i in 0..25 {
            state.add_event(HistoricalEvent::new(
                EventType::Discovery,
                i as i32,
                format!("Event {}", i),
            ));
        }

        // Page 1, size 10
        let page1 = state.events_paginated(1, 10);
        assert_eq!(page1.len(), 10);

        // Page 2, size 10
        let page2 = state.events_paginated(2, 10);
        assert_eq!(page2.len(), 10);

        // Page 3, size 10 (only 5 remaining)
        let page3 = state.events_paginated(3, 10);
        assert_eq!(page3.len(), 5);

        // Out of range page
        let page4 = state.events_paginated(10, 10);
        assert!(page4.is_empty());
    }

    #[test]
    fn test_significant_events() {
        let mut state = HistoryState::new();

        // SettlementFounded is significant
        state.add_event(HistoricalEvent::new(
            EventType::SettlementFounded,
            100,
            "Significant Event".to_string(),
        ));

        // Plague is not significant by default
        state.add_event(HistoricalEvent::new(
            EventType::Plague,
            200,
            "Not Significant".to_string(),
        ));

        let significant = state.significant_events();
        assert_eq!(significant.len(), 1);
    }

    #[test]
    fn test_add_and_retrieve_figures() {
        let mut state = HistoryState::new();

        let mut figure = HistoricalFigure::new("Alexander".to_string(), "human".to_string(), -356);
        figure.add_deed(DeedType::FoundedCity, "Alexandria".to_string(), -332);
        figure.add_title("The Great");

        state.add_figure(figure);

        assert_eq!(state.figures_count(), 1);

        let notable = state.notable_figures(10);
        assert_eq!(notable.len(), 1);
        assert_eq!(notable[0].name, "Alexander");
    }

    #[test]
    fn test_figures_alive_in() {
        let mut state = HistoryState::new();

        // Figure born in year 100, died in year 150
        let mut figure1 = HistoricalFigure::new("Person 1".to_string(), "human".to_string(), 100);
        figure1.death_year = 150;
        state.add_figure(figure1);

        // Figure born in year 200, still alive (death_year = 0)
        let figure2 = HistoricalFigure::new("Person 2".to_string(), "human".to_string(), 200);
        state.add_figure(figure2);

        // Person 1 died in 150, so not alive in 175
        let alive_in_175 = state.figures_alive_in(175);
        assert_eq!(alive_in_175.len(), 0);

        // Person 1 was alive in 125 (between birth and death)
        let alive_in_125 = state.figures_alive_in(125);
        assert_eq!(alive_in_125.len(), 1);
        assert_eq!(alive_in_125[0].name, "Person 1");

        // Person 2 born in 200, so alive in 250
        let alive_in_250 = state.figures_alive_in(250);
        assert_eq!(alive_in_250.len(), 1);
        assert_eq!(alive_in_250[0].name, "Person 2");
    }

    #[test]
    fn test_total_population() {
        let mut state = HistoryState::new();

        let settlement1 = Settlement {
            id: Uuid::new_v4(),
            name: "City 1".to_string(),
            location: 1,
            society_id: Uuid::new_v4(),
            population: 1000,
            founding_year: 100,
            food_production: 0.0,
            food_consumption: 0.0,
            resource_production: std::collections::HashMap::new(),
        };

        let settlement2 = Settlement {
            id: Uuid::new_v4(),
            name: "City 2".to_string(),
            location: 2,
            society_id: Uuid::new_v4(),
            population: 500,
            founding_year: 150,
            food_production: 0.0,
            food_consumption: 0.0,
            resource_production: std::collections::HashMap::new(),
        };

        state.add_settlement(settlement1);
        state.add_settlement(settlement2);

        assert_eq!(state.total_population(), 1500);
    }

    #[test]
    fn test_cataclysmic_artifacts() {
        let mut state = HistoryState::new();

        let mut cataclysmic =
            Artifact::new("Doomsday Device".to_string(), ArtifactType::Device, -1000);
        cataclysmic.power = 0.95;
        cataclysmic.effects.push(ArtifactEffect {
            effect_type: ArtifactEffectType::TerrainDestruction,
            description: "Destroys everything".to_string(),
            magnitude: 1.0,
            affected_area: vec![],
        });

        let normal = Artifact::new("Normal Sword".to_string(), ArtifactType::Weapon, -500);

        state.add_artifact(cataclysmic);
        state.add_artifact(normal);

        let cataclysms = state.cataclysmic_artifacts();
        assert_eq!(cataclysms.len(), 1);
        assert_eq!(cataclysms[0].name, "Doomsday Device");
    }
}
