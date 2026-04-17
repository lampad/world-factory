//! Settlement and civilization system
//!
//! Handles settlement spawning, population growth, and society hierarchy.

use crate::history::beings::{SpeciesStats, SpeciesTemplate};
use crate::world::entities::{Biome, BiomeType, Geography, PolygonMesh};
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// A settlement within a society
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settlement {
    /// Unique identifier
    pub id: Uuid,

    /// Settlement name
    pub name: String,

    /// Polygon ID where settlement is located
    pub location: u32,

    /// Society ID this settlement belongs to
    pub society_id: Uuid,

    /// Current population
    pub population: u32,

    /// Founding year
    pub founding_year: i32,

    /// Food production per year
    #[serde(default)]
    pub food_production: f64,

    /// Food consumption per year
    #[serde(default)]
    pub food_consumption: f64,

    /// Resource production per year
    #[serde(default)]
    pub resource_production: HashMap<String, f64>,
}

/// Society hierarchy levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SocietyHierarchy {
    /// Small family groups
    Family = 0,
    /// Small band of related families
    Band = 1,
    /// Tribal organization
    Tribe = 2,
    /// Chiefdom with hierarchical leadership
    Chiefdom = 3,
    /// Nation-state level
    Nation = 4,
}

impl SocietyHierarchy {
    /// Get display name
    pub fn name(&self) -> &'static str {
        match self {
            SocietyHierarchy::Family => "Family",
            SocietyHierarchy::Band => "Band",
            SocietyHierarchy::Tribe => "Tribe",
            SocietyHierarchy::Chiefdom => "Chiefdom",
            SocietyHierarchy::Nation => "Nation",
        }
    }

    /// Get population thresholds for this hierarchy level
    pub fn population_thresholds(&self) -> (u32, u32) {
        match self {
            SocietyHierarchy::Family => (1, 25),
            SocietyHierarchy::Band => (25, 50),
            SocietyHierarchy::Tribe => (50, 500),
            SocietyHierarchy::Chiefdom => (500, 10_000),
            SocietyHierarchy::Nation => (10_000, u32::MAX),
        }
    }

    /// Determine hierarchy from population
    pub fn from_population(population: u32) -> Self {
        if population >= 10_000 {
            SocietyHierarchy::Nation
        } else if population >= 500 {
            SocietyHierarchy::Chiefdom
        } else if population >= 50 {
            SocietyHierarchy::Tribe
        } else if population >= 25 {
            SocietyHierarchy::Band
        } else {
            SocietyHierarchy::Family
        }
    }
}

/// Carrying capacity modifiers by biome type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CarryingCapacity {
    /// Base capacity per polygon
    pub base: f64,

    /// Modifiers by biome type (multiplicative)
    #[serde(default)]
    pub biome_modifiers: HashMap<String, f64>,
}

impl Default for CarryingCapacity {
    fn default() -> Self {
        let mut biome_modifiers = HashMap::new();
        biome_modifiers.insert("temperate_rainforest".to_string(), 0.8);
        biome_modifiers.insert("temperate_forest".to_string(), 1.0);
        biome_modifiers.insert("temperate_seasonal_forest".to_string(), 1.1);
        biome_modifiers.insert("grassland".to_string(), 1.2);
        biome_modifiers.insert("woodland".to_string(), 0.9);
        biome_modifiers.insert("tropical_rainforest".to_string(), 0.9);
        biome_modifiers.insert("tropical_savanna".to_string(), 1.0);
        biome_modifiers.insert("tropical_seasonal_forest".to_string(), 0.95);
        biome_modifiers.insert("hills".to_string(), 0.7);
        biome_modifiers.insert("savanna".to_string(), 0.85);
        biome_modifiers.insert("swamp".to_string(), 0.6);
        biome_modifiers.insert("taiga".to_string(), 0.5);
        biome_modifiers.insert("tundra".to_string(), 0.3);
        biome_modifiers.insert("scrubland".to_string(), 0.4);
        biome_modifiers.insert("desert".to_string(), 0.1);
        biome_modifiers.insert("mountain".to_string(), 0.3);
        biome_modifiers.insert("alpine".to_string(), 0.2);
        biome_modifiers.insert("volcanic".to_string(), 0.4);
        biome_modifiers.insert("coastal".to_string(), 0.8);

        Self {
            base: 500.0,
            biome_modifiers,
        }
    }
}

impl CarryingCapacity {
    /// Get carrying capacity for a biome
    pub fn for_biome(&self, biome: &Biome) -> f64 {
        let biome_name = format!("{:?}", biome.biome_type).to_lowercase();
        let modifier = self
            .biome_modifiers
            .get(&biome_name)
            .copied()
            .unwrap_or(0.5);
        self.base * modifier
    }
}

/// Population growth result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PopulationResult {
    /// New population after growth
    pub population: u32,

    /// Number of births
    pub births: u32,

    /// Number of deaths
    pub deaths: u32,

    /// Net migration
    pub migration: i32,

    /// Food surplus or deficit
    pub food_surplus: f64,

    /// Whether settlement collapsed due to starvation
    pub collapsed: bool,
}

/// Civilization engine for settlement spawning and population management
pub struct CivilizationEngine {
    /// Random number generator
    rng: ChaCha8Rng,

    /// Carrying capacity settings
    carrying_capacity: CarryingCapacity,

    /// Settlement name generator data
    name_prefixes: Vec<&'static str>,
    name_suffixes: Vec<&'static str>,
}

impl CivilizationEngine {
    /// Create a new civilization engine with a seed
    pub fn new(seed: u64) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
            carrying_capacity: CarryingCapacity::default(),
            name_prefixes: vec![
                "North", "South", "East", "West", "New", "Old", "High", "Low", "River", "Stone",
                "Oak", "Sun", "Moon", "Star", "Wind",
            ],
            name_suffixes: vec![
                "ville", "ton", "stead", "ford", "bury", "port", "ford", "field", "wood", "dale",
                "vale", "ham", "haven", "gate",
            ],
        }
    }

    /// Find suitable settlement locations from geography
    pub fn find_settlement_locations(&self, geography: &Geography) -> Vec<u32> {
        geography
            .settlement_biomes()
            .iter()
            .filter_map(|&(id, biome)| {
                // Exclude biomes where settlements cannot thrive
                if matches!(
                    biome.biome_type,
                    BiomeType::Desert | BiomeType::Tundra | BiomeType::Arctic | BiomeType::Snow
                ) {
                    None
                } else {
                    Some(id)
                }
            })
            .collect()
    }

    /// Generate initial settlements based on population density config
    pub fn spawn_initial_settlements(
        &mut self,
        geography: &Geography,
        species: &SpeciesTemplate,
        founding_year: i32,
        target_density: f64,
    ) -> Vec<Settlement> {
        let suitable_locations = self.find_settlement_locations(geography);
        if suitable_locations.is_empty() {
            return Vec::new();
        }

        let total_polygons = geography.mesh.len() as f64;
        let suitable_ratio = suitable_locations.len() as f64 / total_polygons;
        let settlement_count = ((total_polygons * suitable_ratio * target_density) as usize)
            .min(suitable_locations.len())
            .max(1);

        // Randomly select locations, preferring better biomes
        let mut scored_locations: Vec<(u32, f64)> = suitable_locations
            .into_iter()
            .filter_map(|id| {
                geography.get_biome(id).map(|biome| {
                    let biome_name = format!("{:?}", biome.biome_type).to_lowercase();
                    let compat = species
                        .biome_compatibility
                        .get(&biome_name)
                        .copied()
                        .unwrap_or(0.5);
                    (id, compat)
                })
            })
            .collect();

        // Sort by compatibility (descending)
        scored_locations.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // Select top locations with some randomization
        let selected_count = settlement_count.min(scored_locations.len());
        let mut settlements = Vec::new();

        for i in 0..selected_count {
            // Add randomness: prefer top candidates but allow some variation
            let idx = if i < scored_locations.len() / 2 {
                i
            } else {
                self.rng.gen_range(i..scored_locations.len())
            };

            let (polygon_id, _) = scored_locations[idx];
            let initial_pop = self.rng.gen_range(20..50);

            let settlement = self.create_settlement(
                polygon_id,
                Uuid::new_v4(), // Will be set properly when assigned to society
                founding_year,
                initial_pop,
            );

            settlements.push(settlement);
        }

        settlements
    }

    /// Create a settlement at a location
    fn create_settlement(
        &mut self,
        location: u32,
        society_id: Uuid,
        founding_year: i32,
        initial_pop: u32,
    ) -> Settlement {
        let name = self.generate_settlement_name();

        Settlement {
            id: Uuid::new_v4(),
            name,
            location,
            society_id,
            population: initial_pop,
            founding_year,
            food_production: 0.0,
            food_consumption: 0.0,
            resource_production: HashMap::new(),
        }
    }

    /// Generate a settlement name
    pub fn generate_settlement_name(&mut self) -> String {
        let prefix = self.name_prefixes[self.rng.gen_range(0..self.name_prefixes.len())];
        let suffix = self.name_suffixes[self.rng.gen_range(0..self.name_suffixes.len())];
        format!("{} {}", prefix, suffix)
    }

    /// Calculate logistic population growth for a single year
    pub fn calculate_population_growth(
        &mut self,
        settlement: &Settlement,
        species: &SpeciesTemplate,
        biome: &Biome,
        carrying_capacity_modifier: f64,
    ) -> PopulationResult {
        let carrying_capacity =
            (self.carrying_capacity.for_biome(biome) * carrying_capacity_modifier) as u32;

        let stats = &species.stats;
        let combined_growth_bonus = species.trait_bonus().growth_modifier;

        // Calculate birth rate with growth modifier
        let effective_birth_rate = stats.reproduction_rate * (1.0 + combined_growth_bonus);
        let births = (settlement.population as f64 * effective_birth_rate) as u32;

        // Calculate death rate (higher when over carrying capacity)
        let overcapacity_ratio = (settlement.population as f64 / carrying_capacity as f64).min(2.0);
        let mortality_multiplier = if overcapacity_ratio > 1.0 {
            1.0 + (overcapacity_ratio - 1.0) * 0.5
        } else {
            1.0
        };
        let effective_death_rate = stats.mortality_rate * mortality_multiplier;
        let deaths = (settlement.population as f64 * effective_death_rate) as u32;

        // Calculate food balance
        // Use a minimum growing season equivalent to ensure settlements can develop
        // (minimum 120 days growing season as baseline for sustainable food production)
        let effective_growing_days = (biome.growing_season_days as f64).max(120.0);
        let food_per_person = effective_growing_days / 365.0;
        // Increased multiplier to 3.0 to ensure settlements can sustain themselves
        let food_production = settlement.population as f64 * food_per_person * 3.0;
        let food_consumption = settlement.population as f64 * stats.food_requirement;
        let food_surplus = food_production - food_consumption;

        // Migration based on food situation
        let migration = if food_surplus < 0.0 {
            // Shrink population and potentially trigger emigration
            let deficit = (-food_surplus / food_consumption).min(0.3);
            -(settlement.population as f64 * deficit) as i32
        } else {
            0
        };

        // Calculate new population using logistic growth
        let growth_rate = effective_birth_rate - effective_death_rate;
        let capacity_factor = 1.0 - (settlement.population as f64 / carrying_capacity as f64);
        let logistic_growth = growth_rate * capacity_factor;
        let net_change = (settlement.population as f64 * logistic_growth) as i32 + migration;

        let new_population = (settlement.population as i32 + net_change as i32).max(1) as u32;
        let collapsed = new_population <= 5 && food_surplus < -food_consumption * 0.5;

        PopulationResult {
            population: new_population,
            births,
            deaths,
            migration,
            food_surplus,
            collapsed,
        }
    }

    /// Calculate society hierarchy based on total population
    pub fn calculate_society_hierarchy(total_population: u32) -> SocietyHierarchy {
        SocietyHierarchy::from_population(total_population)
    }

    /// Determine if society should transition to a new hierarchy level
    pub fn should_transition_hierarchy(
        current: SocietyHierarchy,
        total_population: u32,
    ) -> Option<SocietyHierarchy> {
        let new = SocietyHierarchy::from_population(total_population);
        if new != current {
            Some(new)
        } else {
            None
        }
    }

    /// Expand territory to adjacent suitable polygons
    pub fn expand_territory(
        &mut self,
        current_territory: &[u32],
        all_polygons: &PolygonMesh,
        biome_map: &HashMap<u32, Biome>,
        max_expansion: usize,
    ) -> Vec<u32> {
        let mut new_territory: Vec<u32> = current_territory.to_vec();
        let mut expansion_pool: Vec<u32> = Vec::new();

        // Find adjacent polygons not already in territory
        for &polygon_id in current_territory {
            if let Some(polygon) = all_polygons.get(polygon_id) {
                for &neighbor_id in &polygon.neighbors {
                    if !new_territory.contains(&neighbor_id) {
                        // Check if biome is suitable
                        if let Some(biome) = biome_map.get(&neighbor_id) {
                            if biome.biome_type.can_settle()
                                && !matches!(
                                    biome.biome_type,
                                    BiomeType::Desert | BiomeType::Tundra | BiomeType::Arctic
                                )
                            {
                                expansion_pool.push(neighbor_id);
                            }
                        }
                    }
                }
            }
        }

        // Randomly select from expansion pool, weighted by biome suitability
        let expansion_count = max_expansion.min(expansion_pool.len());
        expansion_pool.shuffle(&mut self.rng);

        for i in 0..expansion_count {
            let id = expansion_pool[i];
            if !new_territory.contains(&id) {
                new_territory.push(id);
            }
        }

        new_territory
    }

    /// Calculate expansion pressure based on population and territory
    pub fn calculate_expansion_pressure(population: u32, territory_size: usize) -> f64 {
        if territory_size == 0 {
            return 1.0;
        }

        let population_density = population as f64 / territory_size as f64;
        let optimal_density = 100.0; // Ideal population per polygon

        if population_density > optimal_density * 1.5 {
            1.0 // Maximum pressure
        } else if population_density > optimal_density {
            0.7
        } else if population_density > optimal_density * 0.5 {
            0.3
        } else {
            0.1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::WorldConfig;
    use crate::world::entities::{Point2D, Polygon, PolygonMesh};

    fn create_test_geography() -> (Geography, HashMap<u32, Biome>) {
        let mut mesh = PolygonMesh::new(4, 4);
        let mut biomes = HashMap::new();

        // Create test polygons with various biomes
        for i in 0..16 {
            let points = vec![
                Point2D::new(0.0, 0.0),
                Point2D::new(1.0, 0.0),
                Point2D::new(1.0, 1.0),
                Point2D::new(0.0, 1.0),
            ];
            mesh.add_polygon(Polygon::new(i, points));

            // Assign biomes based on position
            let biome = match i {
                0 => BiomeType::Ocean,
                1 => BiomeType::Desert,
                2 => BiomeType::Grassland,
                3 => BiomeType::TemperateForest,
                4 => BiomeType::Tundra,
                _ => BiomeType::TemperateSeasonalForest,
            };

            let temp = 0.5 + (i as f64 * 0.02);
            let precip = 0.5 + ((16 - i) as f64 * 0.02);
            let b = Biome::new(temp, precip, 0.2);
            biomes.insert(i, b);
        }

        let mut geo = Geography::new(mesh);
        // Manually populate biomes since there's no public setter
        for (id, biome) in biomes.iter() {
            geo.biomes.insert(*id, biome.clone());
        }
        (geo, biomes)
    }

    #[test]
    fn test_settlement_spawning() {
        let (geo, _) = create_test_geography();
        let species = SpeciesTemplate::human();
        let mut engine = CivilizationEngine::new(12345);

        let settlements = engine.spawn_initial_settlements(&geo, &species, 0, 0.1);

        // Should spawn at least one settlement in suitable biomes
        assert!(!settlements.is_empty());
    }
}
