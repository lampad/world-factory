//! API module for HTTP endpoints
//!
//! REST API for world generation and management.

pub mod handlers;

use axum::{
    routing::{delete, get, post},
    Router,
};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::services::ServeDir;

use crate::persistence::Storage;

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    /// Storage backend
    pub storage: Arc<RwLock<Storage>>,
}

impl AppState {
    /// Create new app state
    pub fn new(storage: Storage) -> Self {
        Self {
            storage: Arc::new(RwLock::new(storage)),
        }
    }
}

/// Create the API router
pub fn create_router(state: AppState) -> Router {
    let web_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("web");

    Router::new()
        // World management
        .route("/api/v1/worlds", post(handlers::create_world))
        .route("/api/v1/worlds", get(handlers::list_worlds))
        .route("/api/v1/worlds/:id", get(handlers::get_world))
        .route("/api/v1/worlds/:id", delete(handlers::delete_world))
        // World data
        .route("/api/v1/worlds/:id/planet", get(handlers::get_planet))
        .route("/api/v1/worlds/:id/map", get(handlers::get_map_data))
        // History
        .route("/api/v1/worlds/:id/history", get(handlers::get_history))
        .route(
            "/api/v1/worlds/:id/history/events",
            get(handlers::get_events),
        )
        .route("/api/v1/worlds/:id/figures", get(handlers::get_figures))
        .route(
            "/api/v1/worlds/:id/settlements",
            get(handlers::get_settlements),
        )
        .route(
            "/api/v1/worlds/:id/settlements/map",
            get(handlers::get_settlements_map),
        )
        .route(
            "/api/v1/worlds/:id/figures/:figure_id",
            get(handlers::get_figure_detail),
        )
        .route(
            "/api/v1/worlds/:id/resources/summary",
            get(handlers::get_resource_summary),
        )
        .route(
            "/api/v1/worlds/:id/disasters",
            get(handlers::get_active_disasters),
        )
        .route("/api/v1/worlds/:id/artifacts", get(handlers::get_artifacts))
        // Export
        .route("/api/v1/worlds/:id/export", get(handlers::export_world_wfw))
        .route(
            "/api/v1/worlds/:id/export.json",
            get(handlers::export_world_json),
        )
        // Serve web UI and static files
        .route("/", get(handlers::serve_index))
        .nest_service("/css", ServeDir::new(&web_dir.join("css")))
        .nest_service("/js", ServeDir::new(&web_dir.join("js")))
        .with_state(state)
}
