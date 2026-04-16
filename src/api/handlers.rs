//! API handlers
//!
//! Request handlers for HTTP endpoints.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use uuid::Uuid;

use super::AppState;
use crate::config::WorldConfig;
use crate::persistence::{Storage, WorldMetadata, StorageError};
use axum::response::Response;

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
}

impl IntoResponse for StorageError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            StorageError::NotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            StorageError::Io(_) => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
            StorageError::Parse(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            StorageError::InvalidFormat(_) => (StatusCode::BAD_REQUEST, self.to_string()),
        };

        let body = Json(ErrorResponse { error: message });
        (status, body).into_response()
    }
}

/// Create a new world
pub async fn create_world(
    State(state): State<AppState>,
    Json(req): Json<CreateWorldRequest>,
) -> Result<Json<WorldMetadata>, StorageError> {
    let config = req.config.unwrap_or_default();
    config.validate().map_err(|e| StorageError::InvalidFormat(e.to_string()))?;

    // TODO: Generate world using generation engine
    // For now, create a placeholder world
    let mesh = crate::world::entities::PolygonMesh::new(config.dimensions.width, config.dimensions.height);
    let geo = crate::world::entities::Geography::new(mesh);
    let planet = crate::world::entities::Planet::new(req.name.clone(), geo);

    let seed = rand::random();
    let world = crate::world::World::new(req.name.clone(), config, planet, seed);

    let storage = state.storage.read().await;
    storage.save(&world)?;

    Ok(Json(crate::persistence::WorldMetadata {
        id: world.id,
        name: world.name.clone(),
        created_at: world.created_at,
        updated_at: world.updated_at,
        current_year: world.current_year,
        config: world.config.clone(),
    }))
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
) -> Result<Json<crate::world::entities::Planet>, StorageError> {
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

    let map_data = MapData {
        width: world.config.dimensions.width,
        height: world.config.dimensions.height,
        polygons: world.planet.geography.mesh.polygons.iter().map(|p| PolygonData {
            id: p.id,
            vertices: p.vertices.clone(),
            centroid: p.centroid,
            elevation: p.elevation,
            biome: world.planet.geography.biomes.get(&p.id)
                .map(|b| b.biome_type as u8)
                .unwrap_or(0),
        }).collect(),
    };

    Ok(Json(map_data))
}

/// Get history
pub async fn get_history(
    _id: Path<Uuid>,
) -> Result<Json<HistoryData>, StorageError> {
    // Placeholder - will return empty history for now
    Ok(Json(HistoryData {
        events: vec![],
        figures: vec![],
        current_year: 0,
    }))
}

/// Get events (paginated)
pub async fn get_events(
    _id: Path<Uuid>,
    Query(params): Query<EventsQuery>,
) -> Result<Json<EventsResponse>, StorageError> {
    // Placeholder
    Ok(Json(EventsResponse {
        events: vec![],
        total: 0,
        page: params.page,
        page_size: params.page_size,
    }))
}

/// Get historical figures
pub async fn get_figures(
    _id: Path<Uuid>,
) -> Result<Json<Vec<crate::history::HistoricalFigure>>, StorageError> {
    // Placeholder
    Ok(Json(vec![]))
}

/// Export world as JSON
pub async fn export_world(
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

/// Serve visualizer files
pub async fn serve_visual(
    Path(path): Path<String>,
) -> impl IntoResponse {
    // Static file serving would go here
    StatusCode::NOT_FOUND
}

// Response types

#[derive(serde::Serialize)]
pub struct MapData {
    pub width: u32,
    pub height: u32,
    pub polygons: Vec<PolygonData>,
}

#[derive(serde::Serialize)]
pub struct PolygonData {
    pub id: u32,
    pub vertices: Vec<crate::world::entities::polygon::Point2D>,
    pub centroid: crate::world::entities::polygon::Point2D,
    pub elevation: f64,
    pub biome: u8,
}

#[derive(serde::Serialize)]
pub struct HistoryData {
    pub events: Vec<crate::history::HistoricalEvent>,
    pub figures: Vec<crate::history::HistoricalFigure>,
    pub current_year: i32,
}

#[derive(serde::Deserialize)]
pub struct EventsQuery {
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_page() -> u32 { 1 }
fn default_page_size() -> u32 { 50 }

#[derive(serde::Serialize)]
pub struct EventsResponse {
    pub events: Vec<crate::history::HistoricalEvent>,
    pub total: usize,
    pub page: u32,
    pub page_size: u32,
}
