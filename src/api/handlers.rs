//! API handlers
//!
//! Request handlers for HTTP endpoints.

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use thiserror::Error;
use uuid::Uuid;

use std::collections::HashMap;

use super::AppState;
use crate::config::WorldConfig;
use crate::history::simulation;
use crate::persistence::{StorageError, WorldMetadata};

/// Helper function to categorize resources into groups
fn categorize_resource(resource_type: &str) -> String {
    let mineral_types = [
        "iron", "copper", "gold", "silver", "gems", "stone", "sulfur", "salt",
    ];
    let energy_types = ["coal", "oil", "natural_gas"];
    let material_types = ["clay", "timber", "bamboo"];
    let organic_types = ["fish", "game"];
    let water_types = ["freshwater", "underground_water"];

    if mineral_types.iter().any(|t| resource_type.contains(t)) {
        "Minerals".to_string()
    } else if energy_types.iter().any(|t| resource_type.contains(t)) {
        "Energy".to_string()
    } else if material_types.iter().any(|t| resource_type.contains(t)) {
        "Materials".to_string()
    } else if organic_types.iter().any(|t| resource_type.contains(t)) {
        "Organic".to_string()
    } else if water_types.iter().any(|t| resource_type.contains(t)) {
        "Water".to_string()
    } else {
        "Other".to_string()
    }
}

/// World generation request
#[derive(serde::Deserialize)]
pub struct CreateWorldRequest {
    pub name: String,
    #[serde(default)]
    pub config: Option<WorldConfig>,
}

/// Error response
#[derive(serde::Serialize)]
pub struct ErrorResponse {
    pub error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

/// Generation errors
#[derive(Debug, Error)]
#[allow(dead_code)]
pub enum GenerationError {
    #[error("Voronoi mesh generation failed: {0}")]
    VoronoiGeneration(String),

    #[error("Geography generation failed: {0}")]
    GeographyGeneration(String),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("Internal generation error: {0}")]
    Internal(String),
}

impl IntoResponse for StorageError {
    fn into_response(self) -> Response {
        let (status, message, details) = match &self {
            StorageError::NotFound(_) => (
                StatusCode::NOT_FOUND,
                self.to_string(),
                Some("World not found in storage".to_string()),
            ),
            StorageError::Io(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Storage I/O error".to_string(),
                Some(self.to_string()),
            ),
            StorageError::Parse(_) => (
                StatusCode::BAD_REQUEST,
                "Failed to parse world data".to_string(),
                Some(self.to_string()),
            ),
            StorageError::InvalidFormat(msg) => (
                StatusCode::BAD_REQUEST,
                "Invalid world format".to_string(),
                Some(msg.clone()),
            ),
        };

        let body = Json(ErrorResponse {
            error: message,
            details,
        });
        (status, body).into_response()
    }
}

impl IntoResponse for GenerationError {
    fn into_response(self) -> Response {
        let (status, message, details) = match &self {
            GenerationError::VoronoiGeneration(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "World generation failed".to_string(),
                Some(msg.clone()),
            ),
            GenerationError::GeographyGeneration(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Geography generation failed".to_string(),
                Some(msg.clone()),
            ),
            GenerationError::InvalidConfig(msg) => (
                StatusCode::BAD_REQUEST,
                "Invalid configuration".to_string(),
                Some(msg.clone()),
            ),
            GenerationError::Internal(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal error".to_string(),
                Some(msg.clone()),
            ),
        };

        let body = Json(ErrorResponse {
            error: message,
            details,
        });
        (status, body).into_response()
    }
}

impl From<anyhow::Error> for GenerationError {
    fn from(e: anyhow::Error) -> Self {
        GenerationError::Internal(e.to_string())
    }
}

/// Create a new world
pub async fn create_world(
    State(state): State<AppState>,
    Json(req): Json<CreateWorldRequest>,
) -> Result<Json<WorldMetadata>, StorageError> {
    // Validate name
    if req.name.trim().is_empty() {
        return Err(StorageError::InvalidFormat(
            "World name cannot be empty".to_string(),
        ));
    }

    let config = req.config.unwrap_or_default();
    config
        .validate()
        .map_err(|e| StorageError::InvalidFormat(e.to_string()))?;

    // Generate world using full pipeline: Voronoi → Geography → Planet
    let world = generate_world(&req.name, &config)
        .map_err(|e| StorageError::InvalidFormat(e.to_string()))?;

    let storage = state.storage.read().await;
    storage.save(&world)?;

    Ok(Json(world.metadata()))
}

/// Generate a complete world using the full generation pipeline
///
/// Pipeline:
/// 1. Voronoi mesh generation (with Lloyd relaxation)
/// 2. Geography generation (elevations, tectonics, oceans)
/// 3. Erosion simulation
/// 4. River generation
/// 5. Climate calculation
/// 6. Biome assignment
/// 7. Resource spawning
/// 8. History simulation (pre-history years)
pub fn generate_world(
    name: &str,
    config: &WorldConfig,
) -> Result<crate::world::World, GenerationError> {
    // Use provided seed or generate random
    let seed = config.seed.unwrap_or_else(rand::random);

    // Step 1: Generate Voronoi mesh
    let num_points = (config.dimensions.width * config.dimensions.height / 2).max(16);
    let mesh = crate::world::generation::voronoi::generate_voronoi_mesh(
        config.dimensions.width,
        config.dimensions.height,
        num_points,
        config.geography.lloyd_relaxation_iterations,
        seed,
    );

    // Validate mesh has polygons
    if mesh.is_empty() {
        return Err(GenerationError::VoronoiGeneration(
            "Generated mesh has no polygons".to_string(),
        ));
    }

    // Step 2: Generate full geography using GeographyGenerator
    let mut geo_generator = crate::world::generation::GeographyGenerator::new(config, seed);
    let geography = geo_generator.generate(mesh);

    // Validate geography
    if geography.biomes.is_empty() {
        return Err(GenerationError::GeographyGeneration(
            "No biomes were assigned".to_string(),
        ));
    }

    // Step 3: Create planet with generated geography
    let planet = crate::world::Planet::new(name.to_string(), geography);

    // Step 4: Create world with generated planet
    let mut world = crate::world::World::new(name.to_string(), config.clone(), planet, seed);

    // Step 5: Run history simulation (pre-history years)
    if config.time.pre_history_years > 0 {
        let _stats = simulation::simulate_history(&mut world, config);
        // Stats are available for logging/debugging if needed
        // e.g., log::info!("History simulation: {} events, {} settlements, {} figures, {} artifacts",
        //     stats.events_generated, stats.settlements_spawned, stats.figures_created, stats.artifacts_created);
    }

    Ok(world)
}

/// List all worlds
pub async fn list_worlds(
    State(state): State<AppState>,
) -> Result<Json<Vec<WorldMetadata>>, StorageError> {
    let storage = state.storage.read().await;
    let worlds = storage.list_worlds()?;
    Ok(Json(worlds))
}

/// Get world metadata
pub async fn get_world(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<WorldMetadata>, StorageError> {
    let storage = state.storage.read().await;
    let metadata = storage.load_metadata(id)?;
    Ok(Json(metadata))
}

/// Delete a world
pub async fn delete_world(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StorageError> {
    let storage = state.storage.read().await;
    storage.delete(id)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get planet data
pub async fn get_planet(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<crate::world::Planet>, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(id)?;
    Ok(Json(world.planet))
}

/// Get map render data
pub async fn get_map_data(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<MapData>, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(id)?;

    // Build polygon data with biome info
    let polygons: Vec<PolygonData> = world
        .planet
        .geography
        .mesh
        .polygons
        .iter()
        .map(|p| {
            let biome_data = world.planet.geography.biomes.get(&p.id);
            PolygonData {
                id: p.id,
                vertices: p.vertices.clone(),
                centroid: p.centroid,
                elevation: p.elevation,
                biome: biome_data.map(|b| b.biome_type as u8).unwrap_or(0),
                temperature: biome_data.map(|b| b.temperature),
                precipitation: biome_data.map(|b| b.precipitation),
            }
        })
        .collect();

    // Build resource data
    let resources: Vec<ResourceData> = world
        .planet
        .geography
        .resources
        .iter()
        .map(|(poly_id, deposit)| {
            deposit
                .resources
                .iter()
                .map(|r| ResourceData {
                    polygon_id: *poly_id,
                    resource_type: format!("{:?}", r.resource_type).to_lowercase(),
                    abundance: r.abundance,
                })
                .collect::<Vec<_>>()
        })
        .flatten()
        .collect();

    let map_data = MapData {
        width: world.config.dimensions.width,
        height: world.config.dimensions.height,
        polygons,
        resources,
    };

    Ok(Json(map_data))
}

/// Get history summary
pub async fn get_history(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<HistorySummary>, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(id)?;

    Ok(Json(HistorySummary {
        current_year: world.current_year,
        events_count: world.history.events_count(),
        figures_count: world.history.figures_count(),
        settlements_count: world.history.settlements_count(),
        artifacts_count: world.history.artifacts_count(),
    }))
}

/// Get events (paginated)
pub async fn get_events(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(params): Query<EventsQuery>,
) -> Result<Json<EventsResponse>, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(id)?;

    // Filter by type if specified
    let events: Vec<_> = if let Some(type_filter) = &params.event_type {
        world
            .history
            .events()
            .iter()
            .filter(|e| {
                let type_str = format!("{:?}", e.event_type).to_lowercase();
                type_str == type_filter.to_lowercase()
            })
            .cloned()
            .collect()
    } else {
        world.history.events().to_vec()
    };

    let total = events.len();
    let page = params.page.unwrap_or(1) as usize;
    let page_size = params.page_size.unwrap_or(50) as usize;
    let start = (page.saturating_sub(1)) * page_size;
    let end = (start + page_size).min(total);

    let page_events = if start < total {
        let slice = &events[start..end];
        slice.to_vec()
    } else {
        vec![]
    };

    Ok(Json(EventsResponse {
        events: page_events,
        total,
        page: params.page.unwrap_or(1),
        page_size: params.page_size.unwrap_or(50),
    }))
}

/// Get historical figures
pub async fn get_figures(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(params): Query<FiguresQuery>,
) -> Result<Json<FiguresResponse>, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(id)?;

    let figures = if params.notable_only.unwrap_or(false) {
        world.history.notable_figures(params.limit.unwrap_or(50))
    } else {
        world.history.figures().to_vec()
    };

    Ok(Json(FiguresResponse {
        figures,
        total: world.history.figures_count(),
    }))
}

/// Get settlements
pub async fn get_settlements(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<crate::history::Settlement>>, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(id)?;

    Ok(Json(world.history.settlements().to_vec()))
}

/// Get settlements with territory data (for map overlay)
pub async fn get_settlements_map(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<SettlementsMapData>, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(id)?;

    // Build settlements map data
    let settlements: Vec<SettlementMapData> = world
        .history
        .settlements()
        .iter()
        .map(|s| {
            let polygon = world.planet.geography.mesh.get(s.location);
            SettlementMapData {
                id: s.id,
                name: s.name.clone(),
                population: s.population,
                location: s.location,
                society_id: s.society_id,
                founding_year: s.founding_year,
                centroid: polygon.map(|p| p.centroid),
            }
        })
        .collect();

    // Calculate territory per society
    let mut society_territories: HashMap<Uuid, Vec<u32>> = HashMap::new();
    for settlement in &settlements {
        society_territories
            .entry(settlement.society_id)
            .or_default()
            .push(settlement.location);
    }

    let territories: Vec<TerritoryData> = society_territories
        .into_iter()
        .map(|(society_id, polygon_ids)| TerritoryData {
            society_id,
            polygon_ids,
        })
        .collect();

    Ok(Json(SettlementsMapData {
        settlements,
        territories,
    }))
}

/// Get figure details with full biography
pub async fn get_figure_detail(
    State(state): State<AppState>,
    Path((world_id, figure_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<FigureDetail>, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(world_id)?;

    // Find the figure
    let figure = world
        .history
        .figures()
        .iter()
        .find(|f| f.id == figure_id)
        .ok_or_else(|| StorageError::NotFound(figure_id))?;

    // Find related events
    let related_events: Vec<RelatedEvent> = world
        .history
        .events()
        .iter()
        .filter(|e| e.participants.iter().any(|p| p.id == figure_id))
        .map(|e| RelatedEvent {
            id: e.id,
            year: e.year,
            event_type: format!("{:?}", e.event_type),
            description: e.description.clone(),
        })
        .collect();

    // Find related settlements
    let related_settlements: Vec<SettlementRef> = world
        .history
        .settlements()
        .iter()
        .filter(|s| {
            figure
                .society_id
                .map(|sid| s.society_id == sid)
                .unwrap_or(false)
        })
        .map(|s| SettlementRef {
            id: s.id,
            name: s.name.clone(),
            population: s.population,
        })
        .collect();

    Ok(Json(FigureDetail {
        figure: figure.clone(),
        related_events,
        related_settlements,
    }))
}

/// Get resource summary for dashboard
pub async fn get_resource_summary(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ResourceSummary>, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(id)?;

    let mut resource_counts: HashMap<String, u32> = HashMap::new();
    let mut total_abundance = 0.0;

    for deposit in world.planet.geography.resources.values() {
        for resource in &deposit.resources {
            let type_key = format!("{:?}", resource.resource_type).to_lowercase();
            *resource_counts.entry(type_key).or_insert(0) += 1;
            total_abundance += resource.abundance;
        }
    }

    // Count by category
    let mut category_counts: HashMap<String, u32> = HashMap::new();
    for (resource_type, count) in &resource_counts {
        let category = categorize_resource(resource_type);
        *category_counts.entry(category).or_insert(0) += count;
    }

    let distribution: Vec<ResourceCategoryData> = category_counts
        .into_iter()
        .map(|(category, count)| ResourceCategoryData {
            category,
            count,
            percentage: if resource_counts.values().sum::<u32>() > 0 {
                (count as f64 / resource_counts.values().sum::<u32>() as f64 * 100.0) as f32
            } else {
                0.0
            },
        })
        .collect();

    Ok(Json(ResourceSummary {
        total_locations: world.planet.geography.resources.len(),
        total_resources: resource_counts.values().sum::<u32>() as usize,
        average_abundance: if world.planet.geography.resources.len() > 0 {
            total_abundance / world.planet.geography.resources.len() as f64
        } else {
            0.0
        },
        distribution,
        resource_counts,
    }))
}

/// Get active disasters (recent natural disaster events)
pub async fn get_active_disasters(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ActiveDisastersData>, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(id)?;

    // Get recent natural disaster events
    let disasters: Vec<DisasterInfo> = world
        .history
        .events()
        .iter()
        .filter(|e| {
            let type_str = format!("{:?}", e.event_type).to_lowercase();
            type_str.contains("natural_disaster") || type_str.contains("disaster")
        })
        .map(|e| {
            // Calculate severity based on location impact
            let affected_polygons = if let Some(loc) = e.location_id {
                // Count settlements affected by this location
                world
                    .history
                    .settlements()
                    .iter()
                    .filter(|s| s.location == loc)
                    .count()
            } else {
                0
            };
            DisasterInfo {
                id: e.id,
                year: e.year,
                description: e.description.clone(),
                location_id: e.location_id,
                severity: if affected_polygons > 3 {
                    "high"
                } else if affected_polygons > 0 {
                    "medium"
                } else {
                    "low"
                }
                .to_string(),
                affected_settlements: affected_polygons,
            }
        })
        .collect();

    // Also find current disasters from world state if available
    let ongoing: Vec<OngoingDisaster> = vec![]; // Placeholder for future disaster tracking

    Ok(Json(ActiveDisastersData {
        recent_disasters: disasters,
        ongoing_disasters: ongoing,
    }))
}

/// Get artifacts
pub async fn get_artifacts(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<crate::history::Artifact>>, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(id)?;

    Ok(Json(world.history.artifacts().to_vec()))
}

/// Export world as .wfw tarball (download)
pub async fn export_world_wfw(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Response, StorageError> {
    let storage = state.storage.read().await;

    // Check if world exists
    if !storage.exists(id) {
        return Err(StorageError::NotFound(id));
    }

    // Get world path
    let path = storage.world_path(id);

    // Read file contents
    let contents = tokio::fs::read(&path)
        .await
        .map_err(|e| StorageError::Io(e))?;

    let mut headers = HeaderMap::new();
    headers.insert(
        axum::http::header::CONTENT_TYPE,
        "application/octet-stream".parse().unwrap(),
    );
    headers.insert(
        axum::http::header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"{}.wfw\"", id)
            .parse()
            .unwrap(),
    );
    headers.insert(
        axum::http::header::CONTENT_LENGTH,
        contents.len().to_string().parse().unwrap(),
    );

    let mut res = axum::response::Response::new(axum::body::Body::from(contents));
    *res.headers_mut() = headers;
    Ok(res)
}

/// Export world as JSON
pub async fn export_world_json(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<String, StorageError> {
    let storage = state.storage.read().await;
    let world = storage.load(id)?;
    let json = serde_json::to_string_pretty(&world).map_err(|e| StorageError::Parse(e))?;
    Ok(json)
}

/// Serve index.html
pub async fn serve_index() -> impl IntoResponse {
    let html = include_str!("../../web/index.html");
    axum::response::Html(html)
}

// Response types

#[derive(serde::Serialize)]
pub struct MapData {
    pub width: u32,
    pub height: u32,
    pub polygons: Vec<PolygonData>,
    pub resources: Vec<ResourceData>,
}

#[derive(serde::Serialize)]
pub struct PolygonData {
    pub id: u32,
    pub vertices: Vec<crate::world::entities::polygon::Point2D>,
    pub centroid: crate::world::entities::polygon::Point2D,
    pub elevation: f64,
    pub biome: u8,
    pub temperature: Option<f64>,
    pub precipitation: Option<f64>,
}

#[derive(serde::Serialize)]
pub struct ResourceData {
    pub polygon_id: u32,
    #[serde(rename = "type")]
    pub resource_type: String,
    pub abundance: f64,
}

#[derive(serde::Serialize)]
pub struct HistorySummary {
    pub current_year: i32,
    pub events_count: usize,
    pub figures_count: usize,
    pub settlements_count: usize,
    pub artifacts_count: usize,
}

#[derive(Deserialize)]
pub struct EventsQuery {
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub page_size: Option<u32>,
    #[serde(default)]
    pub event_type: Option<String>,
}

#[derive(serde::Serialize)]
pub struct EventsResponse {
    pub events: Vec<crate::history::HistoricalEvent>,
    pub total: usize,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Deserialize)]
pub struct FiguresQuery {
    #[serde(default)]
    pub notable_only: Option<bool>,
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(serde::Serialize)]
pub struct FiguresResponse {
    pub figures: Vec<crate::history::HistoricalFigure>,
    pub total: usize,
}

/// Map data for political boundaries
#[derive(serde::Serialize)]
pub struct SettlementsMapData {
    pub settlements: Vec<SettlementMapData>,
    pub territories: Vec<TerritoryData>,
}

#[derive(serde::Serialize)]
pub struct SettlementMapData {
    pub id: Uuid,
    pub name: String,
    pub population: u32,
    pub location: u32,
    pub society_id: Uuid,
    pub founding_year: i32,
    pub centroid: Option<crate::world::entities::polygon::Point2D>,
}

#[derive(serde::Serialize)]
pub struct TerritoryData {
    pub society_id: Uuid,
    pub polygon_ids: Vec<u32>,
}

/// Detailed figure data with related entities
#[derive(serde::Serialize)]
pub struct FigureDetail {
    pub figure: crate::history::HistoricalFigure,
    pub related_events: Vec<RelatedEvent>,
    pub related_settlements: Vec<SettlementRef>,
}

#[derive(serde::Serialize)]
pub struct RelatedEvent {
    pub id: Uuid,
    pub year: i32,
    #[serde(rename = "type")]
    pub event_type: String,
    pub description: String,
}

#[derive(serde::Serialize)]
pub struct SettlementRef {
    pub id: Uuid,
    pub name: String,
    pub population: u32,
}

/// Resource summary for dashboard
#[derive(serde::Serialize)]
pub struct ResourceSummary {
    pub total_locations: usize,
    pub total_resources: usize,
    pub average_abundance: f64,
    pub distribution: Vec<ResourceCategoryData>,
    pub resource_counts: HashMap<String, u32>,
}

#[derive(serde::Serialize)]
pub struct ResourceCategoryData {
    pub category: String,
    pub count: u32,
    pub percentage: f32,
}

/// Active disasters data
#[derive(serde::Serialize)]
pub struct ActiveDisastersData {
    pub recent_disasters: Vec<DisasterInfo>,
    pub ongoing_disasters: Vec<OngoingDisaster>,
}

#[derive(serde::Serialize)]
pub struct DisasterInfo {
    pub id: Uuid,
    pub year: i32,
    pub description: String,
    pub location_id: Option<u32>,
    pub severity: String,
    pub affected_settlements: usize,
}

#[derive(serde::Serialize)]
pub struct OngoingDisaster {
    pub disaster_type: String,
    pub affected_regions: Vec<u32>,
    pub start_year: i32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::WorldConfig;

    /// Small config for fast tests
    fn small_config() -> WorldConfig {
        let mut config = WorldConfig::default();
        config.dimensions.width = 8;
        config.dimensions.height = 8;
        config.geography.erosion_iterations = 5;
        config.geography.lloyd_relaxation_iterations = 1;
        config.seed = Some(42);
        config
    }

    #[test]
    fn test_generate_world_with_small_config() {
        let config = small_config();
        let world = generate_world("Test World", &config).expect("Should generate world");

        // Verify basic structure
        assert_eq!(world.name, "Test World");
        assert!(
            world.planet.geography.mesh.len() > 0,
            "Should have polygons"
        );
        assert!(
            !world.planet.geography.biomes.is_empty(),
            "Should have biomes"
        );
    }

    #[test]
    fn test_generate_world_full_pipeline() {
        let config = small_config();

        let world = generate_world("Pipeline Test", &config).expect("Should generate world");

        // Verify all generation stages completed
        let mesh = &world.planet.geography.mesh;
        assert!(mesh.len() > 5, "Should have generated polygons");

        // Verify biomes assigned
        assert_eq!(
            mesh.len(),
            world.planet.geography.biomes.len() as usize,
            "Each polygon should have a biome"
        );

        // Verify some polygons have resources
        let polygons_with_resources = world.planet.geography.resources.len();
        assert!(
            polygons_with_resources > 0,
            "Should have resources on some polygons"
        );
    }

    #[test]
    fn test_generate_world_seed_reproducibility() {
        let mut config1 = small_config();
        let mut config2 = small_config();
        config2.seed = config1.seed;

        let world1 = generate_world("World 1", &config1).expect("Should generate world 1");
        let world2 = generate_world("World 2", &config2).expect("Should generate world 2");

        // Same seed should produce same polygon count
        assert_eq!(
            world1.planet.geography.mesh.len(),
            world2.planet.geography.mesh.len(),
            "Same seed should produce same polygon count"
        );
    }

    #[test]
    fn test_error_response_serialization() {
        let error = ErrorResponse {
            error: "Test error".to_string(),
            details: Some("Additional details".to_string()),
        };
        let json = serde_json::to_string(&error).unwrap();
        assert!(json.contains("Test error"));
        assert!(json.contains("Additional details"));
    }
}
