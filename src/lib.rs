//! World Factory Library
//!
//! Core library for procedural world and history generation.

pub mod api;
pub mod config;
pub mod history;
pub mod persistence;
pub mod world;

// Re-export commonly used types
pub use config::WorldConfig;
pub use persistence::Storage;
pub use world::World;
