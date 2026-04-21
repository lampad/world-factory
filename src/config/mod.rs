//! Configuration module for World Factory
//!
//! Handles loading and validation of world generation configuration.

#[allow(dead_code)]
pub mod world_config;

#[allow(dead_code)]
pub use world_config::{
    ClimateConfig, GeographyConfig, ResourceConfig, ResourceRichness, WorldConfig,
};
