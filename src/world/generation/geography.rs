//! Geography generator
//!
//! Orchestrates the generation of world geography.

use crate::config::{GeographyConfig, ClimateConfig, ResourceConfig, WorldConfig, ResourceRichness};
use crate::world::entities::{
    PolygonMesh, Polygon, Geography, Planet, Biome, BiomeType, PlateType, PlateBoundaryType,
    resource::{Resource, ResourceDeposit, ResourceType},
    polygon::Point2D,
};
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use std::collections::HashMap;

/// Geography generator
pub struct GeographyGenerator {
    config: GeographyConfig,
    climate_config: ClimateConfig,
    resource_config: ResourceConfig,
    rng: ChaCha8Rng,
}

impl GeographyGenerator {
    /// Create a new geography generator
    pub fn new(
        config: &WorldConfig,
        seed: u64,
    ) -> Self {
        Self {
            config: config.geography.clone(),
            climate_config: config.climate.clone(),
            resource_config: config.resources.clone(),
            rng: ChaCha8Rng::seed_from_u64(seed),
        }
    }

    /// Generate complete geography
    pub fn generate(&mut self, mesh: PolygonMesh) -> Geography {
        let mut geography = Geography::new(mesh);

        // Step 1: Assign elevations
        self.assign_elevations(&mut geography);

        // Step 2: Identify oceans and coastlines
        self.identify_oceans(&mut geography);

        // Step 3: Generate tectonic plates
        self.generate_tectonics(&mut geography);

        // Step 4: Calculate distances from coast
        self.calculate_coastal_distance(&mut geography);

        // Step 5: Apply erosion
        self.apply_erosion(&mut geography);

        // Step 6: Generate rivers
        self.generate_rivers(&mut geography);

        // Step 7: Calculate climate
        self.calculate_climate(&mut geography);

        // Step 8: Assign biomes
        self.assign_biomes(&mut geography);

        // Step 9: Generate resources
        self.generate_resources(&mut geography);

        geography
    }

    /// Assign elevations to polygons
    fn assign_elevations(&mut self, geography: &mut Geography) {
        let mesh = &geography.mesh;

        // Simple elevation based on distance from center (creates island-like pattern)
        // In full implementation, this would use the domain constraints from SPEC
        let center = Point2D::new(
            geography.mesh.width as f64 / 2.0,
            geography.mesh.height as f64 / 2.0,
        );

        let max_dist = (center.x * center.x + center.y * center.y).sqrt();

        for poly in &mut geography.mesh.polygons {
            let dist_from_center = center.distance_to(poly.centroid) / max_dist;

            // Higher elevation near center (mountains), lower at edges (coast)
            // Add noise for variation
            let noise: f64 = self.rng.gen_range(-0.1..0.1);
            poly.elevation = (1.0 - dist_from_center + noise).clamp(0.0, 1.0);

            // Ensure some ocean at edges
            if dist_from_center > 0.8 {
                poly.elevation = self.config.sea_level - 0.1;
            }
        }
    }

    /// Identify ocean polygons based on sea level
    fn identify_oceans(&mut self, geography: &mut Geography) {
        let sea_level = self.config.sea_level;

        let ocean_ids: Vec<u32> = geography.mesh.polygons.iter()
            .filter(|p| p.elevation < sea_level)
            .map(|p| p.id)
            .collect();

        for id in ocean_ids {
            geography.set_ocean(id);
        }

        // Mark coastlines (land adjacent to ocean)
        let coastline_ids: Vec<u32> = geography.mesh.polygons.iter()
            .filter(|p| !p.is_ocean)
            .filter_map(|p| {
                for &neighbor_id in &p.neighbors {
                    if let Some(neighbor) = geography.mesh.get(neighbor_id) {
                        if neighbor.is_ocean {
                            return Some(p.id);
                        }
                    }
                }
                None
            })
            .collect();

        for id in coastline_ids {
            geography.set_coastline(id);
        }
    }

    /// Generate tectonic plates
    fn generate_tectonics(&mut self, geography: &mut Geography) {
        let num_plates = self.config.plate_count as usize;
        let num_polygons = geography.mesh.len();

        if num_polygons == 0 || num_plates == 0 {
            return;
        }

        // Assign polygons to plates randomly
        let mut plate_ids: Vec<u32> = (0..num_polygons)
            .map(|i| (i as u32) % num_plates as u32)
            .collect();

        // Shuffle to randomize plate assignments
        plate_ids.shuffle(&mut self.rng);

        // Create plates
        let mut plates: Vec<super::super::entities::TectonicPlate> = Vec::new();

        for i in 0..num_plates {
            plates.push(super::super::entities::TectonicPlate {
                id: i as u32,
                polygon_ids: Vec::new(),
                plate_type: if self.rng.gen_bool(0.7) {
                    super::super::entities::PlateType::Continental
                } else {
                    super::super::entities::PlateType::Oceanic
                },
                movement_direction: self.rng.gen_range(0.0..std::f64::consts::TAU),
                movement_speed: self.rng.gen_range(0.001..0.01),
            });
        }

        // Assign polygons to plates
        let plate_assignments: Vec<(u32, u32)> = (0..geography.mesh.polygons.len())
            .map(|i| (plate_ids[i], geography.mesh.polygons[i].id))
            .collect();

        for (plate_id, poly_id) in plate_assignments {
            if let Some(plate) = plates.iter_mut().find(|p| p.id == plate_id) {
                plate.polygon_ids.push(poly_id);
            }
            if let Some(poly) = geography.mesh.get_mut(poly_id) {
                poly.plate_id = Some(plate_id);
            }
        }

        // Mark boundaries between plates
        let mut boundaries: Vec<super::super::entities::PlateBoundary> = Vec::new();
        let boundary_poly_ids: Vec<u32> = geography.mesh.polygons.iter()
            .filter_map(|poly| {
                let plate_id = poly.plate_id?;
                for &neighbor_id in &poly.neighbors {
                    if let Some(neighbor) = geography.mesh.get(neighbor_id) {
                        if let Some(neighbor_plate) = neighbor.plate_id {
                            if neighbor_plate != plate_id {
                                return Some(poly.id);
                            }
                        }
                    }
                }
                None
            })
            .collect();

        for id in boundary_poly_ids {
            if let Some(poly) = geography.mesh.get_mut(id) {
                poly.is_boundary = true;
                poly.elevation = (poly.elevation + 0.3).min(1.0);
            }
        }

        // Find all plate boundaries
        for poly in &geography.mesh.polygons {
            if let Some(plate_id) = poly.plate_id {
                for &neighbor_id in &poly.neighbors {
                    if let Some(neighbor) = geography.mesh.get(neighbor_id) {
                        if let Some(neighbor_plate) = neighbor.plate_id {
                            if neighbor_plate != plate_id {
                                // Add to or create boundary
                                let existing_boundary = boundaries.iter_mut()
                                    .find(|b| {
                                        b.polygon_ids.contains(&poly.id) &&
                                        b.polygon_ids.contains(&neighbor_id)
                                    });

                                if let Some(boundary) = existing_boundary {
                                    if !boundary.polygon_ids.contains(&poly.id) {
                                        boundary.polygon_ids.push(poly.id);
                                    }
                                } else {
                                    boundaries.push(super::super::entities::PlateBoundary {
                                        boundary_type: super::super::entities::PlateBoundaryType::Convergent,
                                        polygon_ids: vec![poly.id, neighbor_id],
                                        volcanic_activity: self.rng.gen_range(0.0..0.5),
                                        earthquake_frequency: self.rng.gen_range(0.0..0.3),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        geography.plates = plates;
        geography.boundaries = boundaries;
    }

    /// Calculate distance from coastline for each polygon
    fn calculate_coastal_distance(&mut self, geography: &mut Geography) {
        let coast_ids: Vec<u32> = geography.coastline().to_vec();

        if coast_ids.is_empty() {
            return;
        }

        // BFS from coastlines
        let mut visited: HashMap<u32, f64> = HashMap::new();
        let mut queue: Vec<(u32, f64)> = coast_ids.iter()
            .map(|&id| (id, 0.0))
            .collect();

        while let Some((poly_id, dist)) = queue.pop() {
            if visited.contains_key(&poly_id) {
                continue;
            }

            visited.insert(poly_id, dist);

            if let Some(poly) = geography.mesh.get(poly_id) {
                for &neighbor_id in &poly.neighbors {
                    if !visited.contains_key(&neighbor_id) {
                        queue.push((neighbor_id, dist + 1.0));
                    }
                }
            }
        }

        // Update polygons
        let max_dist = visited.values().cloned().fold(0.0, f64::max);

        for poly in &mut geography.mesh.polygons {
            if let Some(&dist) = visited.get(&poly.id) {
                poly.distance_from_coast = dist / max_dist.max(1.0);
            }
        }
    }

    /// Apply erosion simulation
    fn apply_erosion(&mut self, geography: &mut Geography) {
        let iterations = self.config.erosion_iterations;
        let sea_level = self.config.sea_level;

        for _ in 0..iterations {
            // Build elevation lookup first (immutable borrow of mesh)
            let elevations: std::collections::HashMap<u32, f64> = geography.mesh.polygons
                .iter()
                .map(|p| (p.id, p.elevation))
                .collect();

            // Simple fluvial erosion: water flows downhill, eroding elevation
            for poly in &mut geography.mesh.polygons {
                if poly.is_ocean || poly.is_coast {
                    continue;
                }

                let poly_elevation = poly.elevation;

                // Find lower neighbor using pre-fetched elevations
                let lowest_neighbor_id = poly.neighbors.iter()
                    .filter_map(|&nid| elevations.get(&nid).map(|&e| (nid, e)))
                    .filter(|&(_, e)| e < poly_elevation)
                    .min_by(|&(_, e1), &(_, e2)| e1.partial_cmp(&e2).unwrap_or(std::cmp::Ordering::Equal))
                    .map(|(nid, _)| nid);

                // Erode toward the lowest neighbor
                if let Some(lowest_neighbor_id) = lowest_neighbor_id {
                    if let Some(&lowest_elevation) = elevations.get(&lowest_neighbor_id) {
                        let elevation_diff = poly_elevation - lowest_elevation;
                        let erosion = elevation_diff * 0.001 * poly.moisture.max(0.2);

                        if erosion > 0.0001 {
                            poly.elevation -= erosion;
                        }
                    }
                }
            }
        }

        // Re-check sea level after erosion
        let new_ocean_ids: Vec<u32> = geography.mesh.polygons.iter()
            .filter(|p| p.elevation < sea_level && !p.is_ocean)
            .map(|p| p.id)
            .collect();

        for id in new_ocean_ids {
            if let Some(poly) = geography.mesh.get_mut(id) {
                poly.is_ocean = true;
            }
            geography.set_ocean(id);
        }
    }

    /// Generate rivers from mountains to coast
    fn generate_rivers(&mut self, geography: &mut Geography) {
        let sea_level = self.config.sea_level;

        // Find potential river sources (high elevation inland polygons)
        let sources: Vec<u32> = geography.mesh.polygons.iter()
            .filter(|p| {
                !p.is_ocean &&
                p.elevation > 0.6 &&
                p.distance_from_coast > 0.3
            })
            .map(|p| p.id)
            .collect();

        // Generate rivers from sources
        for &source_id in sources.iter().take(20) {
            if self.rng.gen_bool(0.3) {
                // 30% chance to start a river
                if let Some(river) = self.trace_river(source_id, geography, sea_level) {
                    geography.rivers.push(river);
                }
            }
        }
    }

    /// Trace a river from source to sea
    fn trace_river(
        &self,
        start_id: u32,
        geography: &mut Geography,
        sea_level: f64,
    ) -> Option<Vec<u32>> {
        let mut river: Vec<u32> = Vec::new();
        let mut current_id = start_id;

        // Add initial volume based on elevation
        if let Some(poly) = geography.mesh.get_mut(current_id) {
            poly.river_volume = 0.1 + poly.elevation * 0.2;
        }

        for _step in 0..100 {
            river.push(current_id);

            // Find downhill neighbor
            let mut next_id: Option<u32> = None;
            let mut lowest_elevation = f64::MAX;

            if let Some(current) = geography.mesh.get(current_id) {
                for &neighbor_id in &current.neighbors {
                    if neighbor_id == current_id || river.contains(&neighbor_id) {
                        continue;
                    }

                    if let Some(neighbor) = geography.mesh.get(neighbor_id) {
                        if neighbor.elevation < lowest_elevation {
                            lowest_elevation = neighbor.elevation;
                            next_id = Some(neighbor_id);
                        }
                    }
                }
            }

            match next_id {
                Some(id) => {
                    // Check if we've reached the sea
                    if let Some(poly) = geography.mesh.get(id) {
                        if poly.is_ocean || poly.elevation < sea_level {
                            // River reaches the sea
                            if let Some(river_poly) = geography.mesh.get_mut(current_id) {
                                river_poly.river_volume *= 1.5; // Boost at mouth
                            }
                            break;
                        }
                    }

                    current_id = id;

                    // Increase river volume
                    if let Some(poly) = geography.mesh.get_mut(current_id) {
                        poly.river_volume += 0.05;
                        poly.moisture = (poly.moisture + 0.2).min(1.0);
                    }
                }
                None => break,
            }
        }

        if river.len() >= 3 {
            Some(river)
        } else {
            None
        }
    }

    /// Calculate climate parameters
    fn calculate_climate(&mut self, geography: &mut Geography) {
        let tilt = self.climate_config.axial_tilt;

        // Pre-calculate water proximity for all polygons to avoid nested borrows
        let water_proximities: Vec<f64> = geography.mesh.polygons.iter()
            .map(|p| self.calculate_water_proximity(p.id, geography))
            .collect();

        for (i, poly) in geography.mesh.polygons.iter_mut().enumerate() {
            if poly.is_ocean {
                // Ocean temperature based on latitude
                let lat = (poly.centroid.y - 0.5).abs() * 2.0;
                poly.temperature = (1.0 - lat * 0.8).max(0.1);

                // Ocean is always moist
                poly.moisture = 0.7 + self.rng.gen_range(-0.1..0.1);
            } else {
                // Land temperature based on latitude and elevation
                let lat = (poly.centroid.y - 0.5).abs() * 2.0;
                let base_temp = 1.0 - lat * 0.8;

                // Elevation cooling
                let elev_mod = 1.0 - poly.elevation * 0.4;

                poly.temperature = (base_temp * elev_mod).max(0.0);

                // Precipitation based on distance from ocean and prevailing winds
                // (simplified: moisture from nearby water bodies)
                let water_proximity = water_proximities[i];
                poly.moisture = (water_proximity * 0.6 + poly.elevation * 0.2)
                    .clamp(0.0, 1.0);
            }
        }
    }

    /// Calculate water proximity for a polygon (0.0 - 1.0)
    fn calculate_water_proximity(&self, poly_id: u32, geography: &Geography) -> f64 {
        let poly = match geography.mesh.get(poly_id) {
            Some(p) => p,
            None => return 0.0,
        };

        let mut min_dist = f64::MAX;

        for other in &geography.mesh.polygons {
            if other.is_ocean || other.is_coast {
                let dist = poly.centroid.distance_to(other.centroid);
                min_dist = min_dist.min(dist);
            }
        }

        if min_dist == f64::MAX {
            return 0.0;
        }

        // Closer to water = more moisture
        (1.0 - min_dist.min(1.0)).max(0.0)
    }

    /// Assign biomes based on temperature and precipitation
    fn assign_biomes(&mut self, geography: &mut Geography) {
        for poly in &geography.mesh.polygons {
            let biome = Biome::new(
                poly.temperature,
                poly.moisture,
                poly.elevation,
            );

            // Special handling for oceans
            let final_biome = if poly.is_ocean {
                BiomeType::Ocean
            } else if poly.is_coast && poly.moisture > 0.8 {
                BiomeType::Coastal
            } else {
                biome.biome_type
            };

            let final_biome_obj = Biome {
                biome_type: final_biome,
                climate_zone: biome.climate_zone,
                temperature: poly.temperature,
                precipitation: poly.moisture,
                growing_season_days: biome.growing_season_days,
            };

            geography.biomes.insert(poly.id, final_biome_obj);
        }
    }

    /// Generate resources based on biomes and geology
    fn generate_resources(&mut self, geography: &mut Geography) {
        let richness_multiplier = match self.resource_config.richness {
            ResourceRichness::Poor => 0.5,
            ResourceRichness::Normal => 1.0,
            ResourceRichness::Rich => 1.5,
            ResourceRichness::Abundant => 2.0,
        };

        for poly in &geography.mesh.polygons {
            let biome = geography.biomes.get(&poly.id);

            let mut deposit = ResourceDeposit::new();

            // Try to spawn each resource type
            for resource_type in [
                ResourceType::Stone,
                ResourceType::Iron,
                ResourceType::Coal,
                ResourceType::Copper,
                ResourceType::Timber,
                ResourceType::Fish,
                ResourceType::Game,
                ResourceType::Freshwater,
            ].iter() {
                let base_rate = resource_type.base_spawn_rate();
                let biome_mod = resource_type.biome_modifier(
                    biome.map(|b| b.biome_type).unwrap_or(BiomeType::Grassland)
                );
                let boundary_mod = resource_type.boundary_modifier(poly.is_boundary);

                let final_rate = base_rate * biome_mod * boundary_mod * richness_multiplier;

                if self.rng.gen_bool(final_rate.min(0.8)) {
                    let abundance = self.rng.gen_range(0.3..1.0) * richness_multiplier as f64;
                    let resource = Resource::new(
                        *resource_type,
                        poly.id,
                        abundance.min(1.0),
                        self.rng.gen_bool(0.3),
                    );
                    deposit.add_resource(resource);
                }
            }

            if !deposit.resources.is_empty() {
                geography.resources.insert(poly.id, deposit);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_geography_generation() {
        let mesh = super::super::super::entities::PolygonMesh::new(16, 16);
        let mut geo_gen = GeographyGenerator::new(
            &WorldConfig::default(),
            12345,
        );

        let geography = geo_gen.generate(mesh);

        // Should have biomes assigned
        assert!(!geography.biomes.is_empty());

        // Should have some oceans
        assert!(!geography.oceans().is_empty());

        // Should have some coastlines
        assert!(!geography.coastline().is_empty());
    }
}
