//! World Factory Library
//!
//! Core library for procedural world and history generation.

pub mod config;
pub mod world;
pub mod history;
pub mod persistence;
pub mod api;

// Re-export commonly used types
pub use config::WorldConfig;
pub use world::World;
pub use persistence::Storage;
