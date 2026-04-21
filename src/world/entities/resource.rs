//! Resource types for world generation
//!
//! Defines natural resources that can be found in different biomes.

use super::BiomeType;
use serde::{Deserialize, Serialize};

/// A natural resource type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceType {
    // Minerals
    Iron,
    Copper,
    Gold,
    Silver,
    Gems,
    Stone,

    // Energy resources
    Coal,
    Oil,
    NaturalGas,

    // Materials
    Clay,
    Timber,
    Bamboo,

    // Organic resources
    Fish,
    Game,
    Grain,
    Fruit,

    // Water
    Freshwater,
    UndergroundWater,

    // Special
    Sulfur,
    Salt,
}

impl ResourceType {
    /// Display name
    pub fn name(&self) -> &'static str {
        match self {
            ResourceType::Iron => "Iron Ore",
            ResourceType::Copper => "Copper Ore",
            ResourceType::Gold => "Gold",
            ResourceType::Silver => "Silver",
            ResourceType::Gems => "Gems",
            ResourceType::Stone => "Building Stone",
            ResourceType::Coal => "Coal",
            ResourceType::Oil => "Oil",
            ResourceType::NaturalGas => "Natural Gas",
            ResourceType::Clay => "Clay",
            ResourceType::Timber => "Timber",
            ResourceType::Bamboo => "Bamboo",
            ResourceType::Fish => "Fish",
            ResourceType::Game => "Wild Game",
            ResourceType::Grain => "Fertile Land",
            ResourceType::Fruit => "Fruit",
            ResourceType::Freshwater => "Freshwater",
            ResourceType::UndergroundWater => "Underground Water",
            ResourceType::Sulfur => "Sulfur",
            ResourceType::Salt => "Salt",
        }
    }

    /// Resource category
    pub fn category(&self) -> ResourceCategory {
        match self {
            ResourceType::Iron
            | ResourceType::Copper
            | ResourceType::Gold
            | ResourceType::Silver
            | ResourceType::Gems
            | ResourceType::Stone
            | ResourceType::Sulfur
            | ResourceType::Salt => ResourceCategory::Mineral,

            ResourceType::Coal | ResourceType::Oil | ResourceType::NaturalGas => {
                ResourceCategory::Energy
            }

            ResourceType::Clay | ResourceType::Timber | ResourceType::Bamboo => {
                ResourceCategory::Material
            }

            ResourceType::Fish | ResourceType::Game => ResourceCategory::Organic,

            ResourceType::Grain | ResourceType::Fruit => ResourceCategory::Agricultural,

            ResourceType::Freshwater | ResourceType::UndergroundWater => ResourceCategory::Water,
        }
    }

    /// Is this a mineral resource?
    pub fn is_mineral(&self) -> bool {
        self.category() == ResourceCategory::Mineral
    }

    /// Is this a rare resource?
    pub fn is_rare(&self) -> bool {
        matches!(
            self,
            ResourceType::Gold | ResourceType::Silver | ResourceType::Gems | ResourceType::Oil
        )
    }

    /// Base spawn probability (can be modified by biome and richness)
    pub fn base_spawn_rate(&self) -> f64 {
        match self {
            ResourceType::Stone => 0.8,
            ResourceType::Clay => 0.6,
            ResourceType::Freshwater => 0.7,
            ResourceType::Iron => 0.4,
            ResourceType::Coal => 0.35,
            ResourceType::Copper => 0.3,
            ResourceType::Timber => 0.5,
            ResourceType::Fish => 0.45,
            ResourceType::Game => 0.4,
            ResourceType::Grain => 0.35,
            ResourceType::Fruit => 0.3,
            ResourceType::Salt => 0.2,
            ResourceType::Silver => 0.15,
            ResourceType::Gold => 0.1,
            ResourceType::Gems => 0.08,
            ResourceType::Oil => 0.1,
            ResourceType::NaturalGas => 0.12,
            ResourceType::UndergroundWater => 0.5,
            ResourceType::Sulfur => 0.15,
            ResourceType::Bamboo => 0.3,
        }
    }

    /// Spawn rate modifier based on biome
    pub fn biome_modifier(&self, biome: BiomeType) -> f64 {
        match self {
            ResourceType::Iron | ResourceType::Copper | ResourceType::Stone => {
                if matches!(biome, BiomeType::Mountain | BiomeType::Alpine) {
                    2.0
                } else if matches!(biome, BiomeType::Hills | BiomeType::Woodland) {
                    1.5
                } else {
                    0.5
                }
            }

            ResourceType::Gold | ResourceType::Silver | ResourceType::Gems => {
                if matches!(biome, BiomeType::Mountain | BiomeType::Alpine) {
                    2.5
                } else {
                    0.3
                }
            }

            ResourceType::Coal => {
                if matches!(
                    biome,
                    BiomeType::Taiga
                        | BiomeType::Woodland
                        | BiomeType::Swamp
                        | BiomeType::TemperateForest
                ) {
                    2.0
                } else {
                    0.4
                }
            }

            ResourceType::Oil | ResourceType::NaturalGas => {
                if matches!(
                    biome,
                    BiomeType::Swamp | BiomeType::Coastal | BiomeType::Ocean
                ) {
                    2.5
                } else {
                    0.2
                }
            }

            ResourceType::Clay => {
                if matches!(
                    biome,
                    BiomeType::Swamp
                        | BiomeType::Lake
                        | BiomeType::Freshwater
                        | BiomeType::Grassland
                ) {
                    2.0
                } else {
                    0.4
                }
            }

            ResourceType::Timber => {
                if matches!(
                    biome,
                    BiomeType::TemperateForest
                        | BiomeType::TropicalRainforest
                        | BiomeType::Taiga
                        | BiomeType::Woodland
                ) {
                    2.0
                } else {
                    0.3
                }
            }

            ResourceType::Bamboo => {
                if matches!(
                    biome,
                    BiomeType::TropicalRainforest | BiomeType::TropicalSeasonalForest
                ) {
                    2.5
                } else {
                    0.2
                }
            }

            ResourceType::Fish => {
                if matches!(
                    biome,
                    BiomeType::Ocean | BiomeType::Coastal | BiomeType::Lake | BiomeType::Freshwater
                ) {
                    2.0
                } else {
                    0.2
                }
            }

            ResourceType::Game => {
                if matches!(
                    biome,
                    BiomeType::Woodland
                        | BiomeType::Grassland
                        | BiomeType::Taiga
                        | BiomeType::TemperateForest
                ) {
                    2.0
                } else {
                    0.3
                }
            }

            ResourceType::Grain => {
                if matches!(
                    biome,
                    BiomeType::Grassland | BiomeType::TemperateSeasonalForest | BiomeType::Savanna
                ) {
                    2.0
                } else {
                    0.3
                }
            }

            ResourceType::Fruit => {
                if matches!(
                    biome,
                    BiomeType::TropicalRainforest
                        | BiomeType::TemperateForest
                        | BiomeType::TropicalSavanna
                ) {
                    2.0
                } else {
                    0.3
                }
            }

            ResourceType::Freshwater | ResourceType::UndergroundWater => 1.0,

            ResourceType::Sulfur => {
                if matches!(biome, BiomeType::Volcanic | BiomeType::Mountain) {
                    2.5
                } else {
                    0.3
                }
            }

            ResourceType::Salt => {
                if matches!(biome, BiomeType::Desert | BiomeType::Coastal) {
                    2.0
                } else {
                    0.3
                }
            }
        }
    }

    /// Spawn rate modifier for tectonic boundaries (minerals more common)
    pub fn boundary_modifier(&self, is_boundary: bool) -> f64 {
        if self.is_mineral() && is_boundary {
            1.8
        } else {
            1.0
        }
    }
}

/// Resource category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResourceCategory {
    Mineral,
    Energy,
    Material,
    Organic,
    Agricultural,
    Water,
}

impl ResourceCategory {
    /// Display name
    pub fn name(&self) -> &'static str {
        match self {
            ResourceCategory::Mineral => "Minerals",
            ResourceCategory::Energy => "Energy Resources",
            ResourceCategory::Material => "Materials",
            ResourceCategory::Organic => "Organic Resources",
            ResourceCategory::Agricultural => "Agricultural",
            ResourceCategory::Water => "Water",
        }
    }
}

/// A resource deposit in the world
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    /// Resource type
    pub resource_type: ResourceType,

    /// Polygon ID where this resource is located
    pub polygon_id: u32,

    /// Quantity/extraction difficulty (0.0 - 1.0, higher = more abundant)
    pub abundance: f64,

    /// Is this a surface deposit?
    pub is_surface: bool,

    /// Depth (for underground resources)
    #[serde(default)]
    pub depth: f64,

    /// Accessibility (0.0 - 1.0, how easy to exploit)
    pub accessibility: f64,
}

impl Resource {
    /// Create a new resource
    pub fn new(
        resource_type: ResourceType,
        polygon_id: u32,
        abundance: f64,
        is_surface: bool,
    ) -> Self {
        // Default depth for subsurface resources
        let depth: f64 = if is_surface { 0.0 } else { 0.5 };

        // Accessibility based on abundance and surface
        let accessibility = if is_surface {
            abundance * 0.9
        } else {
            abundance * 0.5 * (1.0 - depth.min(0.8) / 0.8)
        };

        Self {
            resource_type,
            polygon_id,
            abundance,
            is_surface,
            depth: if is_surface { 0.0 } else { 0.5 },
            accessibility,
        }
    }

    /// Create with specific depth
    pub fn with_depth(
        resource_type: ResourceType,
        polygon_id: u32,
        abundance: f64,
        depth: f64,
    ) -> Self {
        let is_surface = depth == 0.0;
        Self {
            resource_type,
            polygon_id,
            abundance,
            is_surface,
            depth,
            accessibility: abundance * 0.5 * (1.0 - depth.min(0.8) / 0.8),
        }
    }
}

/// A collection of resources for a region
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResourceDeposit {
    /// Resources in this deposit
    pub resources: Vec<Resource>,

    /// Total value estimate (normalized)
    #[serde(default)]
    pub total_value: f64,
}

impl ResourceDeposit {
    /// Create empty deposit
    pub fn new() -> Self {
        Self {
            resources: Vec::new(),
            total_value: 0.0,
        }
    }

    /// Add a resource
    pub fn add_resource(&mut self, resource: Resource) {
        self.total_value += resource.abundance * resource.accessibility;
        self.resources.push(resource);
    }

    /// Get resources by type
    pub fn get_by_type(&self, resource_type: ResourceType) -> Vec<&Resource> {
        self.resources
            .iter()
            .filter(|r| r.resource_type == resource_type)
            .collect()
    }

    /// Check if contains a resource type
    pub fn contains(&self, resource_type: ResourceType) -> bool {
        self.resources
            .iter()
            .any(|r| r.resource_type == resource_type)
    }

    /// Get most valuable resource
    pub fn most_valuable(&self) -> Option<&Resource> {
        self.resources.iter().max_by(|a, b| {
            (a.abundance * a.accessibility)
                .partial_cmp(&(b.abundance * b.accessibility))
                .unwrap()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resource_categories() {
        assert_eq!(ResourceType::Iron.category(), ResourceCategory::Mineral);
        assert_eq!(ResourceType::Coal.category(), ResourceCategory::Energy);
        assert_eq!(ResourceType::Timber.category(), ResourceCategory::Material);
        assert_eq!(ResourceType::Fish.category(), ResourceCategory::Organic);
    }

    #[test]
    fn test_biome_modifier() {
        // Mountains should have high iron
        let iron_modifier = ResourceType::Iron.biome_modifier(BiomeType::Mountain);
        assert!(iron_modifier > 1.0);

        // Deserts should have low iron
        let iron_modifier = ResourceType::Iron.biome_modifier(BiomeType::Desert);
        assert!(iron_modifier < 1.0);

        // Ocean should have high fish
        let fish_modifier = ResourceType::Fish.biome_modifier(BiomeType::Ocean);
        assert!(fish_modifier > 1.0);
    }

    #[test]
    fn test_resource_deposit() {
        let mut deposit = ResourceDeposit::new();
        deposit.add_resource(Resource::new(ResourceType::Iron, 1, 0.8, true));
        deposit.add_resource(Resource::new(ResourceType::Fish, 1, 0.3, true));

        assert!(deposit.contains(ResourceType::Iron));
        assert!(!deposit.contains(ResourceType::Gold));
        assert_eq!(deposit.get_by_type(ResourceType::Iron).len(), 1);
    }
}
