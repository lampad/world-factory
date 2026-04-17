//! Integration tests for save/load/export cycle
//!
//! Tests the full cycle of creating a world, saving it, loading it,
//! and exporting it in various formats.

use tempfile::TempDir;
use world_factory::config::WorldConfig;
use world_factory::history::events::EventType;
use world_factory::history::{HistoricalEvent, HistoryState};
use world_factory::persistence::Storage;
use world_factory::world::entities::{Geography, Planet, PolygonMesh};
use world_factory::World;

/// Helper to create a minimal test world
fn create_test_world(name: &str) -> World {
    let mesh = PolygonMesh::new(4, 4);
    let geo = Geography::new(mesh);
    let planet = Planet::new(name.to_string(), geo);
    let config = WorldConfig::default();

    let mut world = World::new(name.to_string(), config, planet, 12345);

    // Add some history data
    world.history.add_event(HistoricalEvent::new(
        EventType::SettlementFounded,
        100,
        "Test settlement founded".to_string(),
    ));
    world.history.add_event(HistoricalEvent::new(
        EventType::Discovery,
        150,
        "A great discovery was made".to_string(),
    ));

    world
}

#[test]
fn test_save_and_load_world() {
    let temp_dir = TempDir::new().unwrap();
    let storage = Storage::new(temp_dir.path()).unwrap();

    // Create and save world
    let world = create_test_world("Save Load Test");
    let world_id = world.id;
    storage.save(&world).unwrap();

    // Load and verify
    let loaded = storage.load(world_id).unwrap();
    assert_eq!(loaded.name, "Save Load Test");
    assert_eq!(loaded.current_year, 0);
    assert_eq!(loaded.history.events_count(), 2);
}

#[test]
fn test_world_metadata_after_save_load() {
    let temp_dir = TempDir::new().unwrap();
    let storage = Storage::new(temp_dir.path()).unwrap();

    let world = create_test_world("Metadata Test");
    let world_id = world.id;
    storage.save(&world).unwrap();

    // Load metadata only
    let metadata = storage.load_metadata(world_id).unwrap();
    assert_eq!(metadata.name, "Metadata Test");
    assert_eq!(metadata.current_year, 0);
    assert!(metadata.config.dimensions.width > 0);

    // Verify it's different from full load (faster)
    let full = storage.load(world_id).unwrap();
    assert_eq!(metadata.id, full.id);
    assert_eq!(metadata.name, full.name);
}

#[test]
fn test_list_worlds() {
    let temp_dir = TempDir::new().unwrap();
    let storage = Storage::new(temp_dir.path()).unwrap();

    // Create multiple worlds
    let world1 = create_test_world("World One");
    let world2 = create_test_world("World Two");
    let world3 = create_test_world("World Three");

    storage.save(&world1).unwrap();
    storage.save(&world2).unwrap();
    storage.save(&world3).unwrap();

    // List and verify
    let worlds = storage.list_worlds().unwrap();
    assert_eq!(worlds.len(), 3);

    // Should be sorted by creation date (newest first)
    let names: Vec<_> = worlds.iter().map(|w| w.name.clone()).collect();
    assert_eq!(names, vec!["World Three", "World Two", "World One"]);
}

#[test]
fn test_delete_world() {
    let temp_dir = TempDir::new().unwrap();
    let storage = Storage::new(temp_dir.path()).unwrap();

    let world = create_test_world("To Delete");
    let world_id = world.id;

    storage.save(&world).unwrap();
    assert!(storage.exists(world_id));

    storage.delete(world_id).unwrap();
    assert!(!storage.exists(world_id));

    // Verify deletion is complete
    let result = storage.load(world_id);
    assert!(result.is_err());
}

#[test]
fn test_delete_nonexistent_world() {
    let temp_dir = TempDir::new().unwrap();
    let storage = Storage::new(temp_dir.path()).unwrap();

    use uuid::Uuid;
    let fake_id = Uuid::new_v4();

    let result = storage.delete(fake_id);
    assert!(result.is_err());
}

#[test]
fn test_save_preserves_history_data() {
    let temp_dir = TempDir::new().unwrap();
    let storage = Storage::new(temp_dir.path()).unwrap();

    let mut world = create_test_world("History Test");

    // Add more complex history
    world.history.add_event(HistoricalEvent::new(
        EventType::WarDeclared,
        200,
        "War was declared".to_string(),
    ));

    let world_id = world.id;
    let events_before = world.history.events_count();
    let figures_before = world.history.figures_count();

    storage.save(&world).unwrap();

    let loaded = storage.load(world_id).unwrap();
    assert_eq!(loaded.history.events_count(), events_before);
    assert_eq!(loaded.history.figures_count(), figures_before);
}

#[test]
fn test_multiple_saves_overwrite() {
    let temp_dir = TempDir::new().unwrap();
    let storage = Storage::new(temp_dir.path()).unwrap();

    let mut world = create_test_world("Overwrite Test");
    let world_id = world.id;

    storage.save(&world).unwrap();

    // Modify and save again
    world.advance_time(50);
    storage.save(&world).unwrap();

    let loaded = storage.load(world_id).unwrap();
    assert_eq!(loaded.current_year, 50);
}

#[test]
fn test_world_path() {
    let temp_dir = TempDir::new().unwrap();
    let storage = Storage::new(temp_dir.path()).unwrap();

    let world = create_test_world("Path Test");
    let world_id = world.id;

    let path = storage.world_path(world_id);
    assert!(path.to_str().unwrap().ends_with(".wfw"));
    assert!(path.to_str().unwrap().contains(&world_id.to_string()));
}

#[test]
fn test_empty_world_list() {
    let temp_dir = TempDir::new().unwrap();
    let storage = Storage::new(temp_dir.path()).unwrap();

    let worlds = storage.list_worlds().unwrap();
    assert!(worlds.is_empty());
}

#[test]
fn test_world_with_default_config() {
    let temp_dir = TempDir::new().unwrap();
    let storage = Storage::new(temp_dir.path()).unwrap();

    let mesh = PolygonMesh::new(10, 10);
    let geo = Geography::new(mesh);
    let planet = Planet::new("Default Config World".to_string(), geo);
    let config = WorldConfig::default();
    let world = World::new("Default Config World".to_string(), config, planet, 99999);

    storage.save(&world).unwrap();

    let loaded = storage.load(world.id).unwrap();
    assert_eq!(loaded.config.dimensions.width, 32);
    assert_eq!(loaded.config.dimensions.height, 32);
}
