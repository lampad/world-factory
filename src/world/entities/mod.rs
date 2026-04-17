//! World entities module
//!
//! Core types for representing a world: polygons, biomes, resources, etc.

#[allow(dead_code)]
pub mod biome;
#[allow(dead_code)]
pub mod planet;
#[allow(dead_code)]
pub mod polygon;
#[allow(dead_code)]
pub mod resource;
#[allow(dead_code)]
pub mod wonders;

#[allow(dead_code)]
pub use biome::{Biome, BiomeType};
#[allow(dead_code)]
pub use planet::{Geography, Planet, PlateBoundary, PlateBoundaryType, PlateType, TectonicPlate};
#[allow(dead_code)]
pub use polygon::PolygonMesh;
#[allow(dead_code)]
pub use resource::ResourceDeposit;
#[allow(dead_code)]
pub use wonders::NaturalWonders;
