//! World storage implementation
//!
//! Saves and loads worlds as tarball archives (.wfw files).

use crate::config::WorldConfig;
use crate::world::World;
use chrono::Utc;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use tar::{Archive, Builder, Header};
use thiserror::Error;
use uuid::Uuid;

/// Storage manager for worlds
#[derive(Debug, Clone)]
pub struct Storage {
    /// Base directory for world storage
    base_dir: PathBuf,
}

impl Storage {
    /// Create a new storage manager
    pub fn new(base_dir: impl Into<PathBuf>) -> io::Result<Self> {
        let base_dir = base_dir.into();
        fs::create_dir_all(&base_dir)?;
        Ok(Self { base_dir })
    }

    /// Get storage directory from environment or default
    pub fn default_dir() -> PathBuf {
        std::env::var("WORLD_FACTORY_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                dirs::data_local_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("world-factory")
                    .join("worlds")
            })
    }

    /// Open storage with default directory
    pub fn default() -> io::Result<Self> {
        Self::new(Self::default_dir())
    }

    /// Get path for a world
    pub fn world_path(&self, id: Uuid) -> PathBuf {
        self.base_dir.join(format!("{}.wfw", id))
    }

    /// Check if a world exists
    pub fn exists(&self, id: Uuid) -> bool {
        self.world_path(id).exists()
    }

    /// List all saved worlds (returns metadata without loading full world)
    pub fn list_worlds(&self) -> io::Result<Vec<WorldMetadata>> {
        let mut worlds = Vec::new();

        for entry in fs::read_dir(&self.base_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("wfw") {
                match Self::load_metadata_from_file(&path) {
                    Ok(metadata) => worlds.push(metadata),
                    Err(e) => {
                        tracing::warn!("Failed to load metadata from {:?}: {}", path, e);
                    }
                }
            }
        }

        // Sort by creation date, newest first
        worlds.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(worlds)
    }

    /// Save a world
    pub fn save(&self, world: &World) -> io::Result<()> {
        let path = self.world_path(world.id);

        // Create tarball
        let file = File::create(&path)?;
        let encoder = GzEncoder::new(BufWriter::new(file), Compression::default());
        let mut tar = Builder::new(encoder);

        // Serialize world to JSON
        let world_json = serde_json::to_string(world)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        // Add world.json
        let mut header = Header::new_gnu();
        header
            .set_path("world.json")
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        header.set_size(world_json.len() as u64);
        header.set_cksum();
        tar.append(&header, Cursor::new(world_json.as_bytes()))
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

        // Finish
        tar.finish()
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

        tracing::info!("Saved world {} to {:?}", world.id, path);
        Ok(())
    }

    /// Load a world by ID
    pub fn load(&self, id: Uuid) -> Result<World, StorageError> {
        let path = self.world_path(id);

        if !path.exists() {
            return Err(StorageError::NotFound(id));
        }

        Self::load_from_file(&path)
    }

    /// Load a world from a file
    pub fn load_from_file(path: &Path) -> Result<World, StorageError> {
        let file = File::open(path).map_err(|e| StorageError::Io(e))?;
        let reader = BufReader::new(file);
        let decoder = GzDecoder::new(reader);
        let mut archive = Archive::new(decoder);

        // Find and read world.json
        for entry in archive.entries()? {
            let mut entry = entry.map_err(|e| StorageError::Io(e))?;
            let entry_path = entry.path().map_err(|e| StorageError::Io(e))?;

            if entry_path.to_str() == Some("world.json") {
                let mut json = String::new();
                entry
                    .read_to_string(&mut json)
                    .map_err(|e| StorageError::Io(e))?;

                let world: World =
                    serde_json::from_str(&json).map_err(|e| StorageError::Parse(e))?;

                return Ok(world);
            }
        }

        Err(StorageError::InvalidFormat(
            "world.json not found".to_string(),
        ))
    }

    /// Load just the metadata without loading full world
    pub fn load_metadata(&self, id: Uuid) -> Result<WorldMetadata, StorageError> {
        let path = self.world_path(id);

        if !path.exists() {
            return Err(StorageError::NotFound(id));
        }

        Self::load_metadata_from_file(&path)
    }

    /// Load metadata from file
    fn load_metadata_from_file(path: &Path) -> Result<WorldMetadata, StorageError> {
        let file = File::open(path).map_err(|e| StorageError::Io(e))?;
        let reader = BufReader::new(file);
        let decoder = GzDecoder::new(reader);
        let mut archive = Archive::new(decoder);

        for entry in archive.entries()? {
            let mut entry = entry.map_err(|e| StorageError::Io(e))?;
            let entry_path = entry.path().map_err(|e| StorageError::Io(e))?;

            if entry_path.to_str() == Some("world.json") {
                let mut json = String::new();
                entry
                    .read_to_string(&mut json)
                    .map_err(|e| StorageError::Io(e))?;

                // Parse just the metadata we need
                #[derive(serde::Deserialize)]
                struct MetaOnly {
                    id: Uuid,
                    name: String,
                    created_at: chrono::DateTime<Utc>,
                    updated_at: chrono::DateTime<Utc>,
                    current_year: i32,
                    config: WorldConfig,
                }

                let meta: MetaOnly =
                    serde_json::from_str(&json).map_err(|e| StorageError::Parse(e))?;

                return Ok(WorldMetadata {
                    id: meta.id,
                    name: meta.name,
                    created_at: meta.created_at,
                    updated_at: meta.updated_at,
                    current_year: meta.current_year,
                    config: meta.config,
                });
            }
        }

        Err(StorageError::InvalidFormat(
            "world.json not found".to_string(),
        ))
    }

    /// Delete a world
    pub fn delete(&self, id: Uuid) -> Result<(), StorageError> {
        let path = self.world_path(id);

        if !path.exists() {
            return Err(StorageError::NotFound(id));
        }

        fs::remove_file(&path).map_err(|e| StorageError::Io(e))?;

        tracing::info!("Deleted world {} from {:?}", id, path);
        Ok(())
    }

    /// Export world to a specific path
    pub fn export_to(&self, id: Uuid, dest: &Path) -> Result<(), StorageError> {
        let world = self.load(id)?;
        let json = serde_json::to_string_pretty(&world).map_err(|e| StorageError::Parse(e))?;

        let mut file = File::create(dest).map_err(|e| StorageError::Io(e))?;
        file.write_all(json.as_bytes())
            .map_err(|e| StorageError::Io(e))?;

        Ok(())
    }
}

/// World metadata for listings
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WorldMetadata {
    pub id: Uuid,
    pub name: String,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
    pub current_year: i32,
    pub config: WorldConfig,
}

impl WorldMetadata {
    /// Get summary string
    pub fn summary(&self) -> String {
        format!(
            "{} (Year {}, {}x{})",
            self.name,
            self.current_year,
            self.config.dimensions.width,
            self.config.dimensions.height
        )
    }
}

/// Storage errors
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("World not found: {0}")]
    NotFound(Uuid),

    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    #[error("Parse error: {0}")]
    Parse(#[from] serde_json::Error),

    #[error("Invalid format: {0}")]
    InvalidFormat(String),
}

// Add dirs dependency for default directory
mod dirs {
    use std::path::PathBuf;

    pub fn data_local_dir() -> Option<PathBuf> {
        #[cfg(target_os = "macos")]
        {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join("Library/Application Support"))
        }
        #[cfg(target_os = "linux")]
        {
            std::env::var("XDG_DATA_HOME")
                .ok()
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::var("HOME")
                        .ok()
                        .map(|h| PathBuf::from(h).join(".local/share"))
                })
        }
        #[cfg(target_os = "windows")]
        {
            std::env::var("LOCALAPPDATA").ok().map(PathBuf::from)
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_storage_save_load() {
        let temp_dir = TempDir::new().unwrap();
        let storage = Storage::new(temp_dir.path()).unwrap();

        // Create a minimal world
        let mesh = crate::world::entities::PolygonMesh::new(4, 4);
        let geo = crate::world::entities::Geography::new(mesh);
        let planet = crate::world::Planet::new("Test".to_string(), geo);
        let config = WorldConfig::default();
        let world = World::new("My World".to_string(), config, planet, 12345);

        let world_id = world.id;

        // Save
        storage.save(&world).unwrap();

        // Load
        let loaded = storage.load(world_id).unwrap();
        assert_eq!(loaded.name, "My World");
        assert_eq!(loaded.current_year, 0);
    }

    #[test]
    fn test_storage_list() {
        let temp_dir = TempDir::new().unwrap();
        let storage = Storage::new(temp_dir.path()).unwrap();

        // Create and save a world
        let mesh = crate::world::entities::PolygonMesh::new(4, 4);
        let geo = crate::world::entities::Geography::new(mesh);
        let planet = crate::world::Planet::new("Test".to_string(), geo);
        let config = WorldConfig::default();
        let world = World::new("World 1".to_string(), config, planet, 111);

        storage.save(&world).unwrap();

        let list = storage.list_worlds().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "World 1");
    }

    #[test]
    fn test_storage_delete() {
        let temp_dir = TempDir::new().unwrap();
        let storage = Storage::new(temp_dir.path()).unwrap();

        let mesh = crate::world::entities::PolygonMesh::new(4, 4);
        let geo = crate::world::entities::Geography::new(mesh);
        let planet = crate::world::Planet::new("Test".to_string(), geo);
        let config = WorldConfig::default();
        let world = World::new("To Delete".to_string(), config, planet, 999);

        let world_id = world.id;
        storage.save(&world).unwrap();
        assert!(storage.exists(world_id));

        storage.delete(world_id).unwrap();
        assert!(!storage.exists(world_id));
    }
}
