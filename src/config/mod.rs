//! Configuration module for World Factory
//!
//! Handles loading and validation of world generation configuration.

pub mod world_config;

pub use world_config::{WorldConfig, DimensionConfig, TimeConfig, GeographyConfig,
                       ClimateConfig, ResourceConfig, SpeciesConfig, ResourceRichness};
