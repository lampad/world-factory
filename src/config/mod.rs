//! Configuration module for World Factory
//!
//! Handles loading and validation of world generation configuration.

pub mod world_config;

pub use world_config::{
    ClimateConfig, DimensionConfig, GeographyConfig, ResourceConfig, ResourceRichness,
    SpeciesConfig, TimeConfig, WorldConfig,
};
