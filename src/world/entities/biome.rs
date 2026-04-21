//! Biome types for world generation
//!
//! Defines the ecological biomes that can exist in a world.

use serde::{Deserialize, Serialize};

/// All possible biome types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BiomeType {
    // Tropical
    TropicalRainforest,
    TropicalSavanna,
    TropicalSeasonalForest,

    // Desert
    Desert,
    Scrubland,

    // Temperate
    TemperateRainforest,
    TemperateForest,
    TemperateSeasonalForest,
    Grassland,
    Woodland,

    // Boreal
    Taiga,
    Snow,

    // Polar
    Tundra,
    Arctic,

    // Freshwater
    Freshwater,
    Lake,
    Swamp,

    // Hills/Mountain variants
    Hills,
    Savanna,

    // Marine
    Ocean,
    Volcanic,
    Coastal,
    Reef,

    // Mountain
    Alpine,
    Mountain,
}

impl BiomeType {
    /// Get display name for the biome
    pub fn name(&self) -> &'static str {
        match self {
            BiomeType::TropicalRainforest => "Tropical Rainforest",
            BiomeType::TropicalSavanna => "Tropical Savanna",
            BiomeType::TropicalSeasonalForest => "Tropical Seasonal Forest",
            BiomeType::Desert => "Desert",
            BiomeType::Scrubland => "Scrubland",
            BiomeType::TemperateRainforest => "Temperate Rainforest",
            BiomeType::TemperateForest => "Temperate Forest",
            BiomeType::TemperateSeasonalForest => "Temperate Seasonal Forest",
            BiomeType::Grassland => "Grassland",
            BiomeType::Woodland => "Woodland",
            BiomeType::Hills => "Hills",
            BiomeType::Savanna => "Savanna",
            BiomeType::Swamp => "Swamp",
            BiomeType::Taiga => "Taiga",
            BiomeType::Snow => "Snow",
            BiomeType::Tundra => "Tundra",
            BiomeType::Arctic => "Arctic",
            BiomeType::Freshwater => "Freshwater",
            BiomeType::Lake => "Lake",
            BiomeType::Ocean => "Ocean",
            BiomeType::Coastal => "Coastal",
            BiomeType::Reef => "Reef",
            BiomeType::Alpine => "Alpine",
            BiomeType::Mountain => "Mountain",
            BiomeType::Volcanic => "Volcanic",
        }
    }

    /// Get base color for visualization (RGB)
    pub fn color(&self) -> (u8, u8, u8) {
        match self {
            BiomeType::TropicalRainforest => (0, 100, 0),
            BiomeType::TropicalSavanna => (154, 205, 50),
            BiomeType::TropicalSeasonalForest => (34, 139, 34),
            BiomeType::Desert => (237, 201, 175),
            BiomeType::Scrubland => (189, 183, 107),
            BiomeType::TemperateRainforest => (0, 80, 0),
            BiomeType::TemperateForest => (34, 139, 34),
            BiomeType::TemperateSeasonalForest => (85, 107, 47),
            BiomeType::Grassland => (124, 252, 0),
            BiomeType::Woodland => (107, 142, 35),
            BiomeType::Hills => (139, 119, 101),
            BiomeType::Savanna => (188, 170, 100),
            BiomeType::Swamp => (47, 79, 79),
            BiomeType::Taiga => (0, 80, 80),
            BiomeType::Snow => (255, 250, 250),
            BiomeType::Tundra => (139, 137, 137),
            BiomeType::Arctic => (255, 255, 255),
            BiomeType::Freshwater => (30, 144, 255),
            BiomeType::Lake => (65, 105, 225),
            BiomeType::Ocean => (0, 119, 190),
            BiomeType::Coastal => (106, 90, 205),
            BiomeType::Reef => (255, 127, 80),
            BiomeType::Alpine => (119, 107, 89),
            BiomeType::Mountain => (139, 137, 137),
            BiomeType::Volcanic => (139, 69, 19),
        }
    }

    /// Get temperature category (0.0 = cold, 1.0 = hot)
    pub fn base_temperature(&self) -> f64 {
        match self {
            BiomeType::TropicalRainforest => 1.0,
            BiomeType::TropicalSavanna => 0.9,
            BiomeType::TropicalSeasonalForest => 0.85,
            BiomeType::Desert => 0.8,
            BiomeType::Scrubland => 0.7,
            BiomeType::TemperateRainforest => 0.6,
            BiomeType::TemperateForest => 0.55,
            BiomeType::TemperateSeasonalForest => 0.5,
            BiomeType::Grassland => 0.5,
            BiomeType::Woodland => 0.45,
            BiomeType::Hills => 0.4,
            BiomeType::Savanna => 0.85,
            BiomeType::Swamp => 0.75,
            BiomeType::Taiga => 0.25,
            BiomeType::Snow => 0.1,
            BiomeType::Tundra => 0.15,
            BiomeType::Arctic => 0.05,
            BiomeType::Freshwater => 0.4,
            BiomeType::Lake => 0.4,
            BiomeType::Ocean => 0.35,
            BiomeType::Coastal => 0.4,
            BiomeType::Reef => 0.85,
            BiomeType::Alpine => 0.1,
            BiomeType::Mountain => 0.15,
            BiomeType::Volcanic => 0.7,
        }
    }

    /// Get moisture requirement (0.0 = arid, 1.0 = wet)
    pub fn moisture_requirement(&self) -> f64 {
        match self {
            BiomeType::TropicalRainforest => 0.95,
            BiomeType::TropicalSavanna => 0.5,
            BiomeType::TropicalSeasonalForest => 0.7,
            BiomeType::Desert => 0.05,
            BiomeType::Scrubland => 0.2,
            BiomeType::TemperateRainforest => 0.9,
            BiomeType::TemperateForest => 0.65,
            BiomeType::TemperateSeasonalForest => 0.55,
            BiomeType::Grassland => 0.4,
            BiomeType::Woodland => 0.35,
            BiomeType::Hills => 0.4,
            BiomeType::Savanna => 0.4,
            BiomeType::Swamp => 0.9,
            BiomeType::Taiga => 0.5,
            BiomeType::Snow => 0.3,
            BiomeType::Tundra => 0.25,
            BiomeType::Arctic => 0.2,
            BiomeType::Freshwater => 1.0,
            BiomeType::Lake => 1.0,
            BiomeType::Ocean => 1.0,
            BiomeType::Coastal => 0.7,
            BiomeType::Reef => 1.0,
            BiomeType::Alpine => 0.3,
            BiomeType::Mountain => 0.25,
            BiomeType::Volcanic => 0.3,
        }
    }

    /// Can settlements exist in this biome?
    pub fn can_settle(&self) -> bool {
        !matches!(
            self,
            BiomeType::Ocean
                | BiomeType::Lake
                | BiomeType::Freshwater
                | BiomeType::Reef
                | BiomeType::Arctic
                | BiomeType::Snow
        )
    }

    /// Is this a water biome?
    pub fn is_water(&self) -> bool {
        matches!(
            self,
            BiomeType::Ocean
                | BiomeType::Lake
                | BiomeType::Freshwater
                | BiomeType::Coastal
                | BiomeType::Reef
        )
    }

    /// Is this a cold biome?
    pub fn is_cold(&self) -> bool {
        matches!(
            self,
            BiomeType::Arctic | BiomeType::Snow | BiomeType::Tundra | BiomeType::Taiga
        )
    }
}

/// Climate zone classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClimateZone {
    /// Hot and wet year-round
    Tropical,
    /// Hot with distinct wet/dry seasons
    Subtropical,
    /// Moderate temperature and precipitation
    Temperate,
    /// Cold with short summers
    Boreal,
    /// Extremely cold, ice-covered
    Arctic,
    /// High elevation
    Alpine,
}

/// A biome assignment for a region
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Biome {
    /// The type of biome
    pub biome_type: BiomeType,

    /// Climate zone
    pub climate_zone: ClimateZone,

    /// Actual temperature (modified by elevation, latitude)
    pub temperature: f64,

    /// Actual precipitation level
    pub precipitation: f64,

    /// Growing season length (days per year)
    pub growing_season_days: u32,
}

impl Biome {
    /// Determine biome type from temperature and precipitation
    pub fn determine_biome(temperature: f64, precipitation: f64, elevation: f64) -> BiomeType {
        // High elevation overrides other factors
        if elevation > 0.75 {
            return BiomeType::Alpine;
        }
        if elevation > 0.55 {
            return BiomeType::Mountain;
        }

        // Arctic/cold regions
        if temperature < 0.15 {
            return BiomeType::Arctic;
        }
        if temperature < 0.25 {
            if precipitation > 0.35 {
                return BiomeType::Tundra;
            } else {
                return BiomeType::Snow;
            }
        }

        // Hot climates
        if temperature > 0.85 {
            if precipitation > 0.65 {
                BiomeType::TropicalRainforest
            } else if precipitation > 0.35 {
                BiomeType::TropicalSeasonalForest
            } else if precipitation > 0.15 {
                BiomeType::TropicalSavanna
            } else {
                BiomeType::Desert
            }
        } else if temperature > 0.6 {
            // Warm temperate
            if precipitation > 0.65 {
                BiomeType::TemperateRainforest
            } else if precipitation > 0.45 {
                BiomeType::TemperateForest
            } else if precipitation > 0.25 {
                BiomeType::TemperateSeasonalForest
            } else if precipitation > 0.12 {
                BiomeType::Grassland
            } else {
                BiomeType::Scrubland
            }
        } else if temperature > 0.35 {
            // Cool temperate
            if precipitation > 0.55 {
                BiomeType::TemperateForest
            } else if precipitation > 0.25 {
                BiomeType::Woodland
            } else {
                BiomeType::Grassland
            }
        } else {
            // Cold temperate/boreal
            if precipitation > 0.35 {
                BiomeType::Taiga
            } else {
                BiomeType::Tundra
            }
        }
    }

    /// Create a biome from temperature and precipitation values
    pub fn new(temperature: f64, precipitation: f64, elevation: f64) -> Self {
        let biome_type = Self::determine_biome(temperature, precipitation, elevation);
        let climate_zone = Self::determine_climate_zone(temperature, elevation);

        // Calculate growing season (simplified)
        let growing_season_days = if temperature > 0.6 && precipitation > 0.3 {
            ((temperature * precipitation * 365.0) as u32).min(365)
        } else if temperature > 0.4 {
            ((temperature * 200.0) as u32).min(200)
        } else {
            0
        };

        Self {
            biome_type,
            climate_zone,
            temperature,
            precipitation,
            growing_season_days,
        }
    }

    /// Determine climate zone
    pub fn determine_climate_zone(temperature: f64, elevation: f64) -> ClimateZone {
        if elevation > 0.6 {
            ClimateZone::Alpine
        } else if temperature < 0.15 {
            ClimateZone::Arctic
        } else if temperature < 0.3 {
            ClimateZone::Boreal
        } else if temperature < 0.6 {
            ClimateZone::Temperate
        } else if temperature < 0.85 {
            ClimateZone::Subtropical
        } else {
            ClimateZone::Tropical
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_biome_determination() {
        // Hot and wet = rainforest
        let biome = Biome::new(0.95, 0.9, 0.1);
        assert_eq!(biome.biome_type, BiomeType::TropicalRainforest);

        // Hot and dry = desert
        let biome = Biome::new(0.9, 0.1, 0.1);
        assert_eq!(biome.biome_type, BiomeType::Desert);

        // Cold and wet = tundra
        let biome = Biome::new(0.2, 0.5, 0.2);
        assert_eq!(biome.biome_type, BiomeType::Tundra);

        // High elevation = alpine
        let biome = Biome::new(0.8, 0.6, 0.85);
        assert_eq!(biome.biome_type, BiomeType::Alpine);
    }

    #[test]
    fn test_can_settle() {
        assert!(Biome::new(0.5, 0.5, 0.2).biome_type.can_settle());
        assert!(!BiomeType::Ocean.can_settle());
        assert!(!BiomeType::Arctic.can_settle());
    }
}
