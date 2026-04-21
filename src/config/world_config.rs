//! World configuration types and loading
//!
//! Configuration for world generation parameters.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Main world configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldConfig {
    /// World name (optional when used as part of CreateWorldRequest)
    #[serde(default)]
    pub name: Option<String>,

    /// Optional seed for reproducible generation
    #[serde(default)]
    pub seed: Option<u64>,

    /// World dimensions
    pub dimensions: DimensionConfig,

    /// Time configuration
    pub time: TimeConfig,

    /// Geography settings
    #[serde(default)]
    pub geography: GeographyConfig,

    /// Climate settings
    #[serde(default)]
    pub climate: ClimateConfig,

    /// Resource settings
    #[serde(default)]
    pub resources: ResourceConfig,

    /// Species configuration
    #[serde(default)]
    pub species: Vec<SpeciesConfig>,
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            name: None,
            seed: None,
            dimensions: DimensionConfig::default(),
            time: TimeConfig::default(),
            geography: GeographyConfig::default(),
            climate: ClimateConfig::default(),
            resources: ResourceConfig::default(),
            species: vec![SpeciesConfig::human()],
        }
    }
}

/// World dimension configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionConfig {
    /// World width (max 64)
    pub width: u32,
    /// World height (max 64)
    pub height: u32,
}

impl Default for DimensionConfig {
    fn default() -> Self {
        Self {
            width: 32,
            height: 32,
        }
    }
}

impl DimensionConfig {
    /// Validate dimensions
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.width == 0 || self.width > 64 {
            return Err(ConfigError::InvalidDimension {
                field: "width".to_string(),
                value: self.width,
                max: 64,
            });
        }
        if self.height == 0 || self.height > 64 {
            return Err(ConfigError::InvalidDimension {
                field: "height".to_string(),
                value: self.height,
                max: 64,
            });
        }
        Ok(())
    }

    /// Total number of cells
    pub fn area(&self) -> u32 {
        self.width * self.height
    }
}

/// Time configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeConfig {
    /// Number of pre-history years to generate
    #[serde(default)]
    pub pre_history_years: u32,

    /// Time scale (years, months, days)
    #[serde(default = "default_time_scale")]
    pub time_scale: String,
}

fn default_time_scale() -> String {
    "years".to_string()
}

impl Default for TimeConfig {
    fn default() -> Self {
        Self {
            pre_history_years: 100,
            time_scale: "years".to_string(),
        }
    }
}

/// Geography configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeographyConfig {
    /// Number of erosion iterations
    #[serde(default = "default_erosion_iterations")]
    pub erosion_iterations: u32,

    /// Mountain roughness factor (0.0 - 1.0)
    #[serde(default = "default_mountain_roughness")]
    pub mountain_roughness: f64,

    /// Sea level as percentage of map (0.0 - 1.0)
    #[serde(default = "default_sea_level")]
    pub sea_level: f64,

    /// Number of tectonic plates to generate
    #[serde(default = "default_plate_count")]
    pub plate_count: u32,

    /// Number of Lloyd relaxation iterations for Voronoi mesh
    #[serde(default = "default_lloyd_relaxation_iterations")]
    pub lloyd_relaxation_iterations: u32,
}

fn default_erosion_iterations() -> u32 {
    100
}

fn default_mountain_roughness() -> f64 {
    0.5
}

fn default_sea_level() -> f64 {
    0.3
}

fn default_plate_count() -> u32 {
    7
}

fn default_lloyd_relaxation_iterations() -> u32 {
    2
}

impl Default for GeographyConfig {
    fn default() -> Self {
        Self {
            erosion_iterations: 100,
            mountain_roughness: 0.5,
            sea_level: 0.3,
            plate_count: 7,
            lloyd_relaxation_iterations: 2,
        }
    }
}

impl GeographyConfig {
    /// Validate geography config
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.mountain_roughness < 0.0 || self.mountain_roughness > 1.0 {
            return Err(ConfigError::OutOfRange {
                field: "mountain_roughness".to_string(),
                value: self.mountain_roughness,
                min: 0.0,
                max: 1.0,
            });
        }
        if self.sea_level < 0.0 || self.sea_level > 1.0 {
            return Err(ConfigError::OutOfRange {
                field: "sea_level".to_string(),
                value: self.sea_level,
                min: 0.0,
                max: 1.0,
            });
        }
        Ok(())
    }
}

/// Climate configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClimateConfig {
    /// Axial tilt in degrees (earthlike = 23.5)
    #[serde(default = "default_axial_tilt")]
    pub axial_tilt: f64,

    /// Disaster frequency
    #[serde(default)]
    pub disaster_frequency: DisasterFrequency,

    /// Year length in days
    #[serde(default = "default_year_length")]
    pub year_length_days: u32,
}

fn default_axial_tilt() -> f64 {
    23.5
}

fn default_year_length() -> u32 {
    365
}

impl Default for ClimateConfig {
    fn default() -> Self {
        Self {
            axial_tilt: 23.5,
            disaster_frequency: DisasterFrequency::Medium,
            year_length_days: 365,
        }
    }
}

/// Disaster frequency setting
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DisasterFrequency {
    #[default]
    Low,
    Medium,
    High,
}

/// Resource configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceConfig {
    /// Resource richness level
    #[serde(default)]
    pub richness: ResourceRichness,

    /// Mineral spawn rate (0.0 - 1.0)
    #[serde(default = "default_mineral_spawn_rate")]
    pub mineral_spawn_rate: f64,

    /// Organic spawn rate (0.0 - 1.0)
    #[serde(default = "default_organic_spawn_rate")]
    pub organic_spawn_rate: f64,
}

fn default_mineral_spawn_rate() -> f64 {
    0.15
}

fn default_organic_spawn_rate() -> f64 {
    0.25
}

impl Default for ResourceConfig {
    fn default() -> Self {
        Self {
            richness: ResourceRichness::Normal,
            mineral_spawn_rate: 0.15,
            organic_spawn_rate: 0.25,
        }
    }
}

impl ResourceConfig {
    /// Validate resource config
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.mineral_spawn_rate < 0.0 || self.mineral_spawn_rate > 1.0 {
            return Err(ConfigError::OutOfRange {
                field: "mineral_spawn_rate".to_string(),
                value: self.mineral_spawn_rate,
                min: 0.0,
                max: 1.0,
            });
        }
        if self.organic_spawn_rate < 0.0 || self.organic_spawn_rate > 1.0 {
            return Err(ConfigError::OutOfRange {
                field: "organic_spawn_rate".to_string(),
                value: self.organic_spawn_rate,
                min: 0.0,
                max: 1.0,
            });
        }
        Ok(())
    }
}

/// Resource richness level
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceRichness {
    #[default]
    Normal,
    Poor,
    Rich,
    Abundant,
}

/// Species configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesConfig {
    /// Species type/name
    pub species_type: String,

    /// Population factor
    #[serde(default = "default_population_factor")]
    pub population_factor: f64,

    /// Expansion rate
    #[serde(default = "default_expansion_rate")]
    pub expansion_rate: f64,
}

fn default_population_factor() -> f64 {
    1.0
}

fn default_expansion_rate() -> f64 {
    0.7
}

impl SpeciesConfig {
    /// Create human species config
    pub fn human() -> Self {
        Self {
            species_type: "human".to_string(),
            population_factor: 1.0,
            expansion_rate: 0.7,
        }
    }
}

/// Configuration errors
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Invalid dimension for '{field}': {value} (max {max})")]
    InvalidDimension { field: String, value: u32, max: u32 },

    #[error("Value for '{field}' out of range: {value} (expected {min} - {max})")]
    OutOfRange {
        field: String,
        value: f64,
        min: f64,
        max: f64,
    },

    #[error("Invalid value for '{field}': {value}")]
    InvalidValue { field: String, value: String },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("YAML parse error: {0}")]
    ParseYaml(#[from] serde_yaml::Error),
}

impl WorldConfig {
    /// Validate all configuration
    pub fn validate(&self) -> Result<(), ConfigError> {
        self.dimensions.validate()?;
        self.geography.validate()?;
        self.resources.validate()?;
        // Time and climate use validated enums/defaults
        Ok(())
    }

    /// Load configuration from a YAML file
    pub fn from_file(path: impl Into<PathBuf>) -> Result<Self, ConfigError> {
        let path = path.into();
        let content = std::fs::read_to_string(&path)?;
        let config: WorldConfig = serde_yaml::from_str(&content)?;
        config.validate()?;
        Ok(config)
    }

    /// Load configuration from a YAML string
    pub fn from_str(yaml: &str) -> Result<Self, ConfigError> {
        let config: WorldConfig = serde_yaml::from_str(yaml)?;
        config.validate()?;
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = WorldConfig::default();
        assert_eq!(config.dimensions.width, 32);
        assert_eq!(config.dimensions.height, 32);
    }

    #[test]
    fn test_dimension_validation() {
        let config = DimensionConfig {
            width: 65,
            height: 32,
        };
        assert!(config.validate().is_err());

        let config = DimensionConfig {
            width: 0,
            height: 32,
        };
        assert!(config.validate().is_err());

        let config = DimensionConfig {
            width: 64,
            height: 64,
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_from_str() {
        let yaml = r#"
name: "Test World"
dimensions:
  width: 32
  height: 32
time:
  pre_history_years: 100
  time_scale: "years"
"#;
        let config = WorldConfig::from_str(yaml).unwrap();
        assert_eq!(config.name.unwrap(), "Test World");
    }
}
