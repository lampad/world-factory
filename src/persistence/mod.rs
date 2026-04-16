//! Persistence module for world storage
//!
//! Handles saving and loading worlds to/from tarball archives.

pub mod storage;

pub use storage::{Storage, StorageError, WorldMetadata};

/// Re-export World type for convenience
pub use crate::world::World;
