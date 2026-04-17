//! World entities module
//!
//! Core types for representing a world: polygons, biomes, resources, etc.

pub mod biome;
pub mod planet;
pub mod polygon;
pub mod resource;
pub mod wonders;

pub use biome::{Biome, BiomeType, ClimateZone};
pub use planet::{Geography, Planet, PlateBoundary, PlateBoundaryType, PlateType, TectonicPlate};
pub use polygon::{BoundingBox, Point2D, Polygon, PolygonMesh};
pub use resource::{Resource, ResourceDeposit, ResourceType};
pub use wonders::{
    BoundingBox2D, NaturalWonder, NaturalWonders, WonderCharacteristics, WonderNames, WonderType,
};
