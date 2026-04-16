//! API module for HTTP endpoints
//!
//! REST API for world generation and management.

pub mod routes;
pub mod handlers;

use axum::{
    Router,
    routing::{get, post, delete},
};
use std::sync::Arc;
use tokio::sync::RwLock;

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
    Router::new()
        // World management
        .route("/api/worlds", post(handlers::create_world))
        .route("/api/worlds", get(handlers::list_worlds))
        .route("/api/worlds/:id", get(handlers::get_world))
        .route("/api/worlds/:id", delete(handlers::delete_world))
        // World data
        .route("/api/worlds/:id/planet", get(handlers::get_planet))
        .route("/api/worlds/:id/map", get(handlers::get_map_data))
        // History
        .route("/api/worlds/:id/history", get(handlers::get_history))
        .route("/api/worlds/:id/history/events", get(handlers::get_events))
        .route("/api/worlds/:id/figures", get(handlers::get_figures))
        // Export
        .route("/api/worlds/:id/export", get(handlers::export_world))
        // Serve web UI
        .route("/", get(handlers::serve_index))
        .route("/visual/:path", get(handlers::serve_visual))
        .with_state(state)
}
