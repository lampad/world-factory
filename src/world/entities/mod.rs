//! World entities module
//!
//! Core types for representing a world: polygons, biomes, resources, etc.

pub mod polygon;
pub mod planet;
pub mod biome;
pub mod resource;

pub use polygon::{Point2D, BoundingBox, Polygon, PolygonMesh};
pub use planet::{Planet, Geography, TectonicPlate, PlateBoundary, PlateType, PlateBoundaryType};
pub use biome::{BiomeType, Biome, ClimateZone};
pub use resource::{ResourceType, Resource, ResourceDeposit};
