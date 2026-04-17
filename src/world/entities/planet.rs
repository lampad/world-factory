//! Planet and geography types
//!
//! Core types for representing a planet's physical characteristics.

use super::super::entities::polygon::Point2D;
use super::super::entities::{
    Biome, BiomeType, NaturalWonders, PolygonMesh, Resource, ResourceDeposit,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A tectonic plate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TectonicPlate {
    /// Unique identifier
    pub id: u32,

    /// Polygon IDs belonging to this plate
    pub polygon_ids: Vec<u32>,

    /// Plate type
    pub plate_type: PlateType,

    /// Movement direction (radians)
    pub movement_direction: f64,

    /// Movement speed (relative units)
    pub movement_speed: f64,
}

/// Type of tectonic plate
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PlateType {
    /// Continental plate
    Continental,
    /// Oceanic plate
    Oceanic,
    /// Mixed continental/oceanic
    Mixed,
}

impl PlateType {
    /// Default density (for geological modeling)
    pub fn density(&self) -> f64 {
        match self {
            PlateType::Continental => 2.7,
            PlateType::Oceanic => 3.0,
            PlateType::Mixed => 2.85,
        }
    }
}

/// Type of plate boundary
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlateBoundaryType {
    /// Plates moving apart (divergent)
    Divergent,
    /// Plates moving together (convergent)
    Convergent,
    /// Plates sliding past each other (transform)
    Transform,
}

/// A boundary between tectonic plates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlateBoundary {
    /// Boundary type
    pub boundary_type: PlateBoundaryType,

    /// Polygon IDs along this boundary
    pub polygon_ids: Vec<u32>,

    /// Volcanic activity level (0.0 - 1.0)
    #[serde(default)]
    pub volcanic_activity: f64,

    /// Earthquake frequency (0.0 - 1.0)
    #[serde(default)]
    pub earthquake_frequency: f64,
}

/// Geography data for a planet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Geography {
    /// The polygon mesh
    pub mesh: PolygonMesh,

    /// Tectonic plates
    pub plates: Vec<TectonicPlate>,

    /// Plate boundaries
    pub boundaries: Vec<PlateBoundary>,

    /// Biomes per polygon (polygon_id -> biome)
    pub biomes: HashMap<u32, Biome>,

    /// Resources per polygon (polygon_id -> resources)
    pub resources: HashMap<u32, ResourceDeposit>,

    /// River paths (ordered polygon IDs)
    #[serde(default)]
    pub rivers: Vec<Vec<u32>>,

    /// Lakes (polygon IDs that are lakes)
    #[serde(default)]
    pub lakes: Vec<u32>,

    /// Average sea level (0.0 - 1.0 normalized elevation)
    #[serde(default)]
    pub sea_level: f64,

    /// Map of coastline polygon IDs
    #[serde(skip)]
    coastline_ids: Vec<u32>,

    /// Map of ocean polygon IDs
    #[serde(skip)]
    ocean_ids: Vec<u32>,

    /// Natural wonders
    #[serde(default)]
    pub natural_wonders: NaturalWonders,
}

impl Geography {
    /// Create new empty geography
    pub fn new(mesh: PolygonMesh) -> Self {
        Self {
            mesh,
            plates: Vec::new(),
            boundaries: Vec::new(),
            biomes: HashMap::new(),
            resources: HashMap::new(),
            rivers: Vec::new(),
            lakes: Vec::new(),
            sea_level: 0.3,
            coastline_ids: Vec::new(),
            ocean_ids: Vec::new(),
            natural_wonders: NaturalWonders::new(),
        }
    }

    /// Get biome for a polygon
    pub fn get_biome(&self, polygon_id: u32) -> Option<&Biome> {
        self.biomes.get(&polygon_id)
    }

    /// Get resources for a polygon
    pub fn get_resources(&self, polygon_id: u32) -> Option<&ResourceDeposit> {
        self.resources.get(&polygon_id)
    }

    /// Get coastline polygon IDs
    pub fn coastline(&self) -> &[u32] {
        &self.coastline_ids
    }

    /// Get ocean polygon IDs
    pub fn oceans(&self) -> &[u32] {
        &self.ocean_ids
    }

    /// Mark a polygon as ocean
    pub fn set_ocean(&mut self, polygon_id: u32) {
        if !self.ocean_ids.contains(&polygon_id) {
            self.ocean_ids.push(polygon_id);
        }
        if let Some(poly) = self.mesh.get_mut(polygon_id) {
            poly.is_ocean = true;
        }
    }

    /// Mark a polygon as coastline
    pub fn set_coastline(&mut self, polygon_id: u32) {
        if !self.coastline_ids.contains(&polygon_id) {
            self.coastline_ids.push(polygon_id);
        }
        if let Some(poly) = self.mesh.get_mut(polygon_id) {
            poly.is_coast = true;
        }
    }

    /// Calculate land coverage (0.0 - 1.0)
    pub fn land_coverage(&self) -> f64 {
        let ocean_count = self.ocean_ids.len();
        let total = self.mesh.len();
        if total == 0 {
            return 0.0;
        }
        1.0 - (ocean_count as f64 / total as f64)
    }

    /// Get suitable settlement biomes
    pub fn settlement_biomes(&self) -> Vec<(u32, &Biome)> {
        self.biomes
            .iter()
            .filter(|(_, biome)| biome.biome_type.can_settle())
            .map(|(&id, biome)| (id, biome))
            .collect()
    }

    /// Get plate for a polygon
    pub fn get_plate(&self, polygon_id: u32) -> Option<&TectonicPlate> {
        self.plates
            .iter()
            .find(|plate| plate.polygon_ids.contains(&polygon_id))
    }

    /// Check if polygon is on a boundary
    pub fn is_boundary(&self, polygon_id: u32) -> bool {
        self.boundaries
            .iter()
            .any(|boundary| boundary.polygon_ids.contains(&polygon_id))
    }

    /// Get mutable reference to natural wonders
    pub fn natural_wonders_mut(&mut self) -> &mut NaturalWonders {
        &mut self.natural_wonders
    }
}

/// A complete planet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Planet {
    /// Planet name
    pub name: String,

    /// Planet type (for future expansion)
    #[serde(default)]
    pub planet_type: String,

    /// Physical geography
    pub geography: Geography,

    /// North pole position (normalized 0-1)
    #[serde(default)]
    pub north_pole: Point2D,

    /// South pole position (normalized 0-1)
    #[serde(default)]
    pub south_pole: Point2D,

    /// Radius (arbitrary units, used for some calculations)
    #[serde(default = "default_radius")]
    pub radius: f64,

    /// Axial tilt in degrees
    #[serde(default = "default_tilt")]
    pub axial_tilt: f64,

    /// Year length in days
    #[serde(default = "default_year_length")]
    pub year_length_days: u32,
}

fn default_radius() -> f64 {
    1.0
}

fn default_tilt() -> f64 {
    23.5
}

fn default_year_length() -> u32 {
    365
}

impl Planet {
    /// Create a new planet with given geography
    pub fn new(name: String, geography: Geography) -> Self {
        Self {
            name,
            planet_type: "earthlike".to_string(),
            geography,
            north_pole: Point2D::new(0.5, 0.0),
            south_pole: Point2D::new(0.5, 1.0),
            radius: 1.0,
            axial_tilt: 23.5,
            year_length_days: 365,
        }
    }

    /// Get latitude for a point (0.0 = equator, 1.0 = pole)
    pub fn latitude(&self, point: Point2D) -> f64 {
        // Simple linear approximation
        let y = point.y;
        if y < 0.5 {
            0.5 - y
        } else {
            y - 0.5
        }
    }

    /// Get temperature modifier from latitude
    pub fn latitude_temperature_modifier(&self, point: Point2D) -> f64 {
        let lat = self.latitude(point);
        // Temperature decreases toward poles
        1.0 - lat * 0.8
    }

    /// Elevation temperature modifier (colder at higher elevations)
    pub fn elevation_temperature_modifier(&self, elevation: f64) -> f64 {
        1.0 - elevation * 0.4
    }

    /// Calculate temperature at a point
    pub fn temperature_at(&self, point: Point2D, base_elevation: f64) -> f64 {
        let lat_mod = self.latitude_temperature_modifier(point);
        let elev_mod = self.elevation_temperature_modifier(base_elevation);
        (lat_mod + elev_mod).min(1.0).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::entities::{Point2D, Polygon, PolygonMesh};

    #[test]
    fn test_planet_temperature() {
        let mesh = PolygonMesh::new(10, 10);
        let geo = Geography::new(mesh);
        let planet = Planet::new("Test".to_string(), geo);

        // Equator should be warmer
        let equator = Point2D::new(0.5, 0.5);
        let pole = Point2D::new(0.5, 0.0);

        let equator_temp = planet.latitude_temperature_modifier(equator);
        let pole_temp = planet.latitude_temperature_modifier(pole);

        assert!(equator_temp > pole_temp);
    }

    #[test]
    fn test_geography_land_coverage() {
        let mut mesh = PolygonMesh::new(4, 4);
        // Add some dummy polygons
        for i in 0..16 {
            mesh.add_polygon(Polygon::new(i, vec![Point2D::new(0.0, 0.0)]));
        }

        let mut geo = Geography::new(mesh);
        geo.set_ocean(0);
        geo.set_ocean(1);
        geo.set_ocean(2);
        geo.set_ocean(3);

        // 12 land out of 16 = 0.75
        assert!((geo.land_coverage() - 0.75).abs() < 0.01);
    }
}
