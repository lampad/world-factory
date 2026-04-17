//! Persistence module for world storage
//!
//! Handles saving and loading worlds to/from tarball archives.

#[allow(dead_code)]
pub mod storage;

#[allow(dead_code)]
pub use storage::{Storage, StorageError, WorldMetadata};

