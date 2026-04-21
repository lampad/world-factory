//! Geography generator
//!
//! Orchestrates the generation of world geography.

use crate::config::{
    ClimateConfig, GeographyConfig, ResourceConfig, ResourceRichness, WorldConfig,
};
use crate::world::entities::{
    polygon::Point2D,
    resource::{Resource, ResourceDeposit, ResourceType},
    Biome, BiomeType, Geography, PolygonMesh,
};
use crate::world::generation::wonders::WonderGenerator;
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use std::collections::HashMap;

/// Geography generator
#[allow(dead_code)]
pub struct GeographyGenerator {
    config: GeographyConfig,
    climate_config: ClimateConfig,
    resource_config: ResourceConfig,
    rng: ChaCha8Rng,
    seed: u64,
}

impl GeographyGenerator {
    /// Create a new geography generator
    pub fn new(config: &WorldConfig, seed: u64) -> Self {
        Self {
            config: config.geography.clone(),
            climate_config: config.climate.clone(),
            resource_config: config.resources.clone(),
            rng: ChaCha8Rng::seed_from_u64(seed),
            seed,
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

        // Step 10: Detect natural wonders
        self.detect_wonders(&mut geography);

        geography
    }

    /// Assign elevations to polygons
    fn assign_elevations(&mut self, geography: &mut Geography) {
        // Create varied elevation with realistic terrain distribution
        let center = Point2D::new(
            geography.mesh.width as f64 / 2.0,
            geography.mesh.height as f64 / 2.0,
        );

        let max_dist = (center.x * center.x * 2.0 + center.y * center.y * 2.0).sqrt();

        // Seed-dependent center offset for varied world shapes
        // Generate offsets in range [-0.15, 0.15] of world dimensions
        let seed_factor = (self.seed % 1000) as f64 / 1000.0;
        let offset_x = (seed_factor - 0.5) * 0.3 * geography.mesh.width as f64;
        let offset_y = ((self.seed / 1000) % 1000) as f64 / 1000.0;
        let offset_y = (offset_y - 0.5) * 0.3 * geography.mesh.height as f64;
        let varied_center = Point2D::new(center.x + offset_x, center.y + offset_y);

        for poly in &mut geography.mesh.polygons {
            let dist_from_center = varied_center.distance_to(poly.centroid) / max_dist;

            // Base elevation - gradually decreasing from center outward
            // Higher base to create more land, but with ocean transition
            let base_elevation = (1.0 - dist_from_center * 0.43) * 0.70;

            // Add noise for variation
            let noise = self.rng.gen_range(-0.03..0.03);

            poly.elevation = (base_elevation + noise).clamp(0.0, 1.0);

            // Create ocean at outer edges - start earlier and be more aggressive
            if dist_from_center > 0.16 {
                // More aggressive ocean creation as we approach edges
                let ocean_factor = ((dist_from_center - 0.16) / 0.84).powf(0.92);
                let ocean_prob = ocean_factor * 0.92;
                if self.rng.gen_bool(ocean_prob) {
                    // Ocean should be clearly below sea level
                    poly.elevation = self.config.sea_level * self.rng.gen_range(0.05..0.35);
                }
            }

            // Occasional high peaks - rare (about 5%)
            if self.rng.gen_bool(0.05) {
                poly.elevation = 0.7 + self.rng.gen_range(0.0..0.3);
            }

            // Occasional hills - more common (about 15%)
            if self.rng.gen_bool(0.15) {
                poly.elevation = 0.35 + self.rng.gen_range(0.0..0.2);
            }
        }
    }

    /// Identify ocean polygons based on sea level
    fn identify_oceans(&mut self, geography: &mut Geography) {
        let sea_level = self.config.sea_level;

        // First pass: identify ocean polygon IDs by elevation
        let potential_ocean_ids: Vec<u32> = geography
            .mesh
            .polygons
            .iter()
            .filter(|poly| poly.elevation < sea_level)
            .map(|poly| poly.id)
            .collect();

        // Find the largest connected ocean region (flood-fill connectivity check)
        // This ensures we don't have isolated inland "oceans"
        let ocean_regions = self.find_connected_regions(&potential_ocean_ids, geography);

        // Keep only the largest ocean region
        let true_ocean_ids: Vec<u32> = if let Some(largest) = ocean_regions.iter().max_by_key(|r| r.len()) {
            largest.clone()
        } else {
            Vec::new()
        };

        // Mark the true oceans
        for &id in &true_ocean_ids {
            if let Some(poly) = geography.mesh.get_mut(id) {
                poly.is_ocean = true;
            }
            geography.set_ocean(id);
        }

        // Mark inland lakes (elevation-based ocean but not connected to main ocean)
        for &id in &potential_ocean_ids {
            if !true_ocean_ids.contains(&id) {
                if let Some(poly) = geography.mesh.get_mut(id) {
                    // Keep low elevation but mark as lake, not ocean
                    poly.is_lake = true;
                }
            }
        }

        // Second pass: identify coastline polygon IDs (only from connected ocean)
        let coast_ids: Vec<u32> = geography
            .mesh
            .polygons
            .iter()
            .filter(|poly| {
                if poly.is_ocean {
                    return false;
                }
                poly.neighbors.iter().any(|&neighbor_id| {
                    geography
                        .mesh
                        .get(neighbor_id)
                        .map(|p| p.is_ocean)
                        .unwrap_or(false)
                })
            })
            .map(|poly| poly.id)
            .collect();

        // Set coastlines on polygons and in geography
        for &id in &coast_ids {
            if let Some(poly) = geography.mesh.get_mut(id) {
                poly.is_coast = true;
            }
            geography.set_coastline(id);
        }
    }

    /// Find all connected regions using flood-fill (BFS)
    fn find_connected_regions(&self, start_ids: &[u32], geography: &Geography) -> Vec<Vec<u32>> {
        let mut visited: std::collections::HashSet<u32> = std::collections::HashSet::new();
        let mut regions: Vec<Vec<u32>> = Vec::new();

        for &start_id in start_ids {
            if visited.contains(&start_id) {
                continue;
            }

            // BFS from this start point
            let mut region: Vec<u32> = Vec::new();
            let mut queue: Vec<u32> = vec![start_id];

            while let Some(poly_id) = queue.pop() {
                if visited.contains(&poly_id) {
                    continue;
                }
                visited.insert(poly_id);
                region.push(poly_id);

                // Add neighbors that are also potential oceans
                if let Some(poly) = geography.mesh.get(poly_id) {
                    for &neighbor_id in &poly.neighbors {
                        if !visited.contains(&neighbor_id) && start_ids.contains(&neighbor_id) {
                            queue.push(neighbor_id);
                        }
                    }
                }
            }

            if !region.is_empty() {
                regions.push(region);
            }
        }

        regions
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
        let polygon_ids: Vec<u32> = geography.mesh.polygons.iter().map(|p| p.id).collect();
        for (i, &poly_id) in polygon_ids.iter().enumerate() {
            let plate_id = plate_ids[i];
            if let Some(plate) = plates.iter_mut().find(|p| p.id == plate_id) {
                plate.polygon_ids.push(poly_id);
            }
            if let Some(poly) = geography.mesh.get_mut(poly_id) {
                poly.plate_id = Some(plate_id);
            }
        }

        // Mark boundaries between plates
        let mut boundaries: Vec<super::super::entities::PlateBoundary> = Vec::new();
        let mut boundary_poly_ids: Vec<u32> = Vec::new();

        for &poly_id in &polygon_ids {
            if let Some(poly) = geography.mesh.get(poly_id) {
                if let Some(plate_id) = poly.plate_id {
                    for &neighbor_id in &poly.neighbors {
                        if let Some(neighbor) = geography.mesh.get(neighbor_id) {
                            if let Some(neighbor_plate) = neighbor.plate_id {
                                if neighbor_plate != plate_id {
                                    // This is a boundary
                                    if !boundary_poly_ids.contains(&poly_id) {
                                        boundary_poly_ids.push(poly_id);
                                    }

                                    // Add to or create boundary
                                    let existing_boundary = boundaries.iter_mut().find(|b| {
                                        b.polygon_ids.contains(&poly_id)
                                            && b.polygon_ids.contains(&neighbor_id)
                                    });

                                    if let Some(boundary) = existing_boundary {
                                        if !boundary.polygon_ids.contains(&poly_id) {
                                            boundary.polygon_ids.push(poly_id);
                                        }
                                    } else {
                                        boundaries.push(super::super::entities::PlateBoundary {
                                            boundary_type: super::super::entities::PlateBoundaryType::Convergent,
                                            polygon_ids: vec![poly_id, neighbor_id],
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
        }

        // Set boundary flags on polygons
        for poly_id in boundary_poly_ids {
            if let Some(poly) = geography.mesh.get_mut(poly_id) {
                poly.is_boundary = true;
                // Modest elevation boost at plate boundaries
                poly.elevation = (poly.elevation + 0.15).min(1.0);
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
        let mut queue: Vec<(u32, f64)> = coast_ids.iter().map(|&id| (id, 0.0)).collect();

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
            // Simple fluvial erosion: water flows downhill, eroding elevation
            // Collect erosion changes first
            let mut changes: Vec<(u32, f64)> = Vec::new();

            for poly in &geography.mesh.polygons {
                if poly.is_ocean || poly.is_coast {
                    continue;
                }

                // Find lower neighbor
                let mut lowest_neighbor_id = None;
                let mut lowest_elevation = f64::MAX;

                for &neighbor_id in &poly.neighbors {
                    if let Some(neighbor) = geography.mesh.get(neighbor_id) {
                        if neighbor.elevation < poly.elevation
                            && neighbor.elevation < lowest_elevation
                        {
                            lowest_elevation = neighbor.elevation;
                            lowest_neighbor_id = Some(neighbor_id);
                        }
                    }
                }

                // Calculate erosion
                if let Some(_neighbor_id) = lowest_neighbor_id {
                    let elevation_diff = poly.elevation - lowest_elevation;
                    let erosion = elevation_diff * 0.001 * poly.moisture.max(0.2);

                    if erosion > 0.0001 {
                        changes.push((poly.id, poly.elevation - erosion));
                    }
                }
            }

            // Apply changes
            for (poly_id, new_elevation) in changes {
                if let Some(poly) = geography.mesh.get_mut(poly_id) {
                    poly.elevation = new_elevation;
                }
            }
        }

        // Re-check sea level after erosion
        let new_ocean_ids: Vec<u32> = geography
            .mesh
            .polygons
            .iter()
            .filter(|poly| poly.elevation < sea_level && !poly.is_ocean)
            .map(|poly| poly.id)
            .collect();

        for id in &new_ocean_ids {
            if let Some(poly) = geography.mesh.get_mut(*id) {
                poly.is_ocean = true;
            }
            geography.set_ocean(*id);
        }
    }

    /// Generate rivers from mountains to coast
    fn generate_rivers(&mut self, geography: &mut Geography) {
        let sea_level = self.config.sea_level;

        // Find potential river sources (high elevation inland polygons)
        // Must be non-ocean, non-coast, high elevation
        let sources: Vec<u32> = geography
            .mesh
            .polygons
            .iter()
            .filter(|p| !p.is_ocean && !p.is_coast && p.elevation > 0.45)
            .map(|p| p.id)
            .collect();

        // Generate rivers from sources
        for &source_id in sources.iter().take(40) {
            if self.rng.gen_bool(0.5) {
                // 50% chance to start a river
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
        _sea_level: f64,
    ) -> Option<Vec<u32>> {
        let mut river: Vec<u32> = Vec::new();
        let mut current_id = start_id;

        // Add initial volume based on elevation
        if let Some(poly) = geography.mesh.get_mut(current_id) {
            poly.river_volume = 0.1 + poly.elevation * 0.2;
        }

        for _step in 0..100 {
            river.push(current_id);

            // Find downhill neighbor (must have lower elevation than current)
            let mut next_id: Option<u32> = None;
            let mut lowest_elevation = f64::MAX;

            if let Some(current) = geography.mesh.get(current_id) {
                let current_elevation = current.elevation;

                for &neighbor_id in &current.neighbors {
                    if neighbor_id == current_id || river.contains(&neighbor_id) {
                        continue;
                    }

                    if let Some(neighbor) = geography.mesh.get(neighbor_id) {
                        // Only consider neighbors that are strictly lower than current
                        if neighbor.elevation < current_elevation
                            && neighbor.elevation < lowest_elevation
                        {
                            lowest_elevation = neighbor.elevation;
                            next_id = Some(neighbor_id);
                        }
                    }
                }
            }

            match next_id {
                Some(id) => {
                    current_id = id;

                    // Increase river volume
                    if let Some(poly) = geography.mesh.get_mut(current_id) {
                        poly.river_volume += 0.05;
                        poly.moisture = (poly.moisture + 0.2).min(1.0);
                    }
                }
                None => {
                    // No downhill neighbor found - check if we should stop at coast
                    if let Some(current_poly) = geography.mesh.get(current_id) {
                        // If this polygon is on coast, the river should end here
                        if current_poly.is_coast {
                            break;
                        }
                    }
                    break;
                }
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
        // Normalize coordinates for climate calculation
        let width = geography.mesh.width as f64;
        let height = geography.mesh.height as f64;

        // Collect climate data for all polygons first
        let climate_data: Vec<(u32, f64, f64)> = geography
            .mesh
            .polygons
            .iter()
            .map(|poly| {
                // Normalize centroid to 0-1 range
                let _norm_x = poly.centroid.x / width;
                let norm_y = poly.centroid.y / height;

                if poly.is_ocean {
                    // Ocean temperature based on latitude (polar cooler, equator warmer)
                    let lat = (norm_y - 0.5).abs() * 2.0;
                    let temperature = (1.0 - lat * 0.8).max(0.1);
                    let moisture = 0.7 + self.rng.gen_range(-0.1..0.1);
                    (poly.id, temperature, moisture)
                } else {
                    // Land temperature based on latitude and elevation
                    // latitude (polar = 1.0 at edges, equator = 0.0 at center)
                    let lat = (norm_y - 0.5).abs() * 2.0;
                    let base_temp = 1.0 - lat * 0.8;
                    let elev_mod = 1.0 - poly.elevation * 0.5;

                    // Very reduced noise for consistent temperature patterns
                    let temp_noise: f64 = self.rng.gen_range(-0.03..0.03);

                    let mut temperature = (base_temp * elev_mod + temp_noise).max(0.0).min(1.0);

                    // Ensure coastal land near poles is warmer to prevent ocean-arctic transitions
                    // Coastal areas moderate temperature more than inland
                    let water_proximity = self.calculate_water_proximity(poly.id, geography);
                    if water_proximity > 0.4 && lat > 0.4 {
                        // Coastal moderating effect: raise temperature for cold coastal land
                        // Lower threshold to cover more coastal areas near high latitudes
                        let coastal_moderation = (1.0 - lat) * 1.5;
                        temperature = (temperature + coastal_moderation).min(1.0);
                    }

                    // Precipitation based on distance from ocean, elevation, and temperature
                    // Higher moisture near coast, rain shadow from elevation
                    let noise: f64 = self.rng.gen_range(-0.08..0.08);
                    // Temperature-based moisture modifier:
                    // - Cold regions near coast: much wetter to prevent extreme biome transitions
                    // - Warm regions: normal precipitation
                    let temp_moisture_mod = 1.0 + 2.0 * temperature;
                    // Base moisture from water proximity
                    let base_moisture = water_proximity * 0.5 * temp_moisture_mod;
                    // Elevation reduces moisture (rain shadow effect)
                    let elevation_effect = poly.elevation * 0.10;
                    // Guaranteed minimum moisture for coastal land to prevent ocean-arctic transitions
                    // Higher threshold to ensure temperate/shrub transition biomes
                    // Unconditionally high for polar coastal land
                    let guaranteed_min = if lat > 0.6 && water_proximity > 0.3 {
                        // Very high minimum for polar coastal areas
                        0.75
                    } else if poly.elevation > 0.5 && water_proximity > 0.4 {
                        // High elevation coastal - ensure high moisture to prevent Arctic/Tundra
                        0.70
                    } else if water_proximity > 0.6 {
                        0.60
                    } else if water_proximity > 0.4 {
                        0.40
                    } else {
                        0.0
                    };
                    let moisture = (base_moisture - elevation_effect + noise)
                        .max(guaranteed_min)
                        .clamp(0.0, 1.0);

                    (poly.id, temperature, moisture)
                }
            })
            .collect();

        // Apply climate data to polygons
        for (poly_id, temperature, moisture) in climate_data {
            if let Some(poly) = geography.mesh.get_mut(poly_id) {
                poly.temperature = temperature;
                poly.moisture = moisture;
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

        // Slower decay - still gives decent moisture at distance 5
        // 1.0 at dist 0, 0.6 at dist 1, 0.4 at dist 2, 0.25 at dist 3, 0.17 at dist 5
        1.0 / (1.0 + min_dist * 0.6)
    }

    /// Assign biomes based on temperature and precipitation
    fn assign_biomes(&mut self, geography: &mut Geography) {
        for poly in &geography.mesh.polygons {
            let biome = Biome::new(poly.temperature, poly.moisture, poly.elevation);

            // Special handling for oceans and lakes
            let final_biome = if poly.is_ocean {
                BiomeType::Ocean
            } else if poly.is_lake {
                // Inland lakes should be freshwater or lake biome
                if poly.moisture > 0.8 && poly.temperature > 0.4 {
                    BiomeType::Swamp
                } else if poly.temperature < 0.3 {
                    BiomeType::Lake
                } else {
                    BiomeType::Freshwater
                }
            } else if poly.is_coast {
                // Coastal areas get appropriate biome based on moisture
                // but coast status should influence the decision
                if poly.moisture > 0.85 {
                    BiomeType::Coastal
                } else if poly.moisture > 0.6 {
                    // Marshy coast
                    if poly.temperature > 0.6 {
                        BiomeType::Swamp
                    } else {
                        BiomeType::Coastal
                    }
                } else if poly.elevation > 0.5 {
                    // High coastal (cliffs, etc.) - prefer Mountain over Desert
                    if poly.temperature < 0.3 {
                        BiomeType::Mountain
                    } else if poly.temperature > 0.7 && poly.moisture < 0.3 {
                        BiomeType::Scrubland
                    } else {
                        BiomeType::Mountain
                    }
                } else {
                    // Regular coastal
                    biome.biome_type
                }
            } else if poly.elevation > 0.75 {
                // High elevation - Alpine unless coastal modifies it
                BiomeType::Alpine
            } else if poly.elevation > 0.55 {
                // Medium-high elevation - Mountain unless coastal
                if poly.temperature < 0.2 {
                    BiomeType::Snow
                } else {
                    BiomeType::Mountain
                }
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
            ]
            .iter()
            {
                let base_rate = resource_type.base_spawn_rate();
                let biome_mod = resource_type
                    .biome_modifier(biome.map(|b| b.biome_type).unwrap_or(BiomeType::Grassland));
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

    /// Detect natural wonders
    fn detect_wonders(&mut self, geography: &mut Geography) {
        let mut wonder_generator = WonderGenerator::new();
        wonder_generator.detect_wonders(geography, &mut self.rng);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
