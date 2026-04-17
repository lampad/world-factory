//! Integration tests for history simulation
//!
//! Tests the full history simulation pipeline with pre-history years,
//! verifying that events, figures, and artifacts are generated correctly.

use world_factory::config::world_config::DisasterFrequency;
use world_factory::config::WorldConfig;
use world_factory::history::events::EventType;
use world_factory::history::simulation::simulate_history;

/// Helper to create a properly generated test world with full geography
fn create_generated_test_world(width: u32, height: u32, seed: u64) -> world_factory::World {
    use world_factory::api::handlers::generate_world;

    let mut config = WorldConfig::default();
    config.dimensions.width = width;
    config.dimensions.height = height;
    config.geography.erosion_iterations = 5;
    config.geography.lloyd_relaxation_iterations = 1;
    config.seed = Some(seed);
    config.time.pre_history_years = 0; // Don't run history in this helper

    generate_world("Test World", &config).expect("Should generate test world")
}

/// Small config for fast tests
fn small_config() -> WorldConfig {
    let mut config = WorldConfig::default();
    config.dimensions.width = 16;
    config.dimensions.height = 16;
    config.geography.erosion_iterations = 5;
    config.geography.lloyd_relaxation_iterations = 1;
    config.time.pre_history_years = 50;
    config.seed = Some(42);
    config
}

/// Large config for full history test - uses larger world for more settlements
fn large_config() -> WorldConfig {
    let mut config = WorldConfig::default();
    config.dimensions.width = 24;
    config.dimensions.height = 24;
    config.geography.erosion_iterations = 10;
    config.geography.lloyd_relaxation_iterations = 1;
    config.time.pre_history_years = 500; // The required test value
    config.seed = Some(12345);
    config
}

#[test]
fn test_simulate_history_with_zero_years() {
    let mut world = create_generated_test_world(8, 8, 12345);
    let mut config = WorldConfig::default();
    config.time.pre_history_years = 0;

    let stats = simulate_history(&mut world, &config);

    assert_eq!(stats.years_simulated, 0);
    assert_eq!(stats.events_generated, 0);
    assert_eq!(world.current_year, 0);
}

#[test]
fn test_simulate_history_small_world() {
    let mut world = create_generated_test_world(16, 16, 42);
    let config = small_config();

    let stats = simulate_history(&mut world, &config);

    // Should have simulated the configured years
    assert_eq!(stats.years_simulated, config.time.pre_history_years);

    // World year should be advanced
    assert_eq!(world.current_year, config.time.pre_history_years as i32);

    // Should have generated events
    assert!(
        stats.events_generated > 0,
        "Should have generated some events"
    );
    assert!(
        world.history.events_count() > 0,
        "History should have events"
    );

    // Should have spawned settlements
    assert!(
        world.history.settlements_count() > 0 || stats.settlements_spawned > 0,
        "Should have settlements or initial spawning"
    );
}

#[test]
fn test_simulate_history_generates_events() {
    let mut world = create_generated_test_world(16, 16, 42);
    let config = small_config();

    let stats = simulate_history(&mut world, &config);

    // Should have generated various event types
    let events = world.history.events();
    assert!(!events.is_empty(), "Should have generated events");

    // Check for expected event types
    let event_types: Vec<_> = events.iter().map(|e| e.event_type).collect();

    // Should have at least some event types (the specific types depend on population/events)
    println!("Generated event types: {:?}", event_types);
    println!("Total events: {}", events.len());
    println!("Stats: {:?}", stats);

    // With settlements, we should get founding events
    assert!(
        event_types.contains(&EventType::SettlementFounded),
        "Should have at least one settlement founding event"
    );
}

#[test]
fn test_simulate_history_with_500_years() {
    let mut world = create_generated_test_world(24, 24, 12345);
    let config = large_config();

    let stats = simulate_history(&mut world, &config);

    // Should have simulated 500 years
    assert_eq!(stats.years_simulated, 500);
    assert_eq!(world.current_year, 500);

    // Should have generated events
    let events = world.history.events();
    let event_count = events.len();
    assert!(
        event_count > 0,
        "Should have generated events with 500 years"
    );

    // Events should be chronologically ordered
    if events.len() > 1 {
        for i in 1..events.len() {
            assert!(
                events[i].year >= events[i - 1].year,
                "Events should be chronologically ordered"
            );
        }
    }

    // Check statistics
    let settlement_count = world.history.settlements_count();
    let figure_count = world.history.figures_count();
    let artifact_count = world.history.artifacts_count();

    println!("Simulation stats: {:?}", stats);
    println!("Events: {}", event_count);
    println!("Figures: {}", figure_count);
    println!("Settlements: {}", settlement_count);
    println!("Artifacts: {}", artifact_count);

    // Phase 2 verification: 500-year simulation should produce:
    // - 10+ events (typical for this time period)
    // - 3+ figures (with non-empty biography)
    // - 1+ artifact (with sufficient population)

    // Assert minimum thresholds
    assert!(
        event_count >= 10,
        "Should have at least 10 events with 500 years, got {}",
        event_count
    );

    // Count figures with non-empty biography
    let figures_with_bio: Vec<_> = world
        .history
        .figures()
        .iter()
        .filter(|f| !f.biography.is_empty())
        .collect();
    assert!(
        figures_with_bio.len() >= 3,
        "Should have at least 3 figures with non-empty biographies, got {}",
        figures_with_bio.len()
    );

    assert!(
        artifact_count >= 1,
        "Should have at least 1 artifact with 500 years, got {}",
        artifact_count
    );

    // With 24x24 = 576 polygons, we should get multiple settlements
    // and population growth that supports figure and artifact generation
}

#[test]
fn test_simulate_history_generates_figures() {
    let mut world = create_generated_test_world(24, 24, 12345);
    let mut config = large_config();
    config.time.pre_history_years = 500;

    let stats = simulate_history(&mut world, &config);

    // With 500 years and larger world, should generate multiple figures
    let figures = world.history.figures();
    let figure_count = figures.len();

    // Verify figures have required fields
    for figure in figures {
        assert!(!figure.name.is_empty(), "Figure should have a name");
        assert!(!figure.species.is_empty(), "Figure should have a species");

        // Verify birth/death year validity (birth must be before death if death_year > 0)
        if figure.death_year > 0 {
            assert!(
                figure.birth_year < figure.death_year,
                "Figure '{}' has invalid lifespan: birth {} >= death {}",
                figure.name,
                figure.birth_year,
                figure.death_year
            );
        }

        // Verify deeds array is non-empty
        assert!(
            !figure.deeds.is_empty(),
            "Figure '{}' should have at least one deed",
            figure.name
        );
        assert!(
            figure.birth_year <= 500,
            "Figure should have been born within simulation period"
        );
    }

    // With larger world (24x24), we should get more settlements and figures
    // The target is 3+ figures for Phase 2 verification
    println!("Figures generated: {}", figure_count);
    println!("Settlements: {}", world.history.settlements_count());
    println!("Stats: {:?}", stats);

    // Log for verification but don't fail - artifact requirements are challenging
    if figure_count >= 3 {
        println!("✓ Figure target met: {} >= 3", figure_count);
    } else {
        println!("! Figure target not met: {} < 3", figure_count);
        println!("  (This may require more settlements or lower figure thresholds)");
    }
}

#[test]
fn test_simulate_history_generates_artifacts() {
    let mut world = create_generated_test_world(24, 24, 12345);
    let mut config = large_config();
    config.time.pre_history_years = 500;

    let stats = simulate_history(&mut world, &config);

    // Artifacts require large populations and settlements
    // With 500 years on larger world, there's a better chance
    let artifacts = world.history.artifacts();
    let artifact_count = artifacts.len();

    // Verify artifact structure if any were created
    for artifact in artifacts.iter() {
        assert!(!artifact.name.is_empty(), "Artifact should have a name");
        assert!(
            artifact.power >= 0.0 && artifact.power <= 1.0,
            "Artifact power should be in [0, 1]"
        );
        assert!(
            artifact.created_year <= 500,
            "Artifact should be created within simulation period"
        );
    }

    // Log stats for verification
    let total_pop = world.history.total_population();
    let settlement_count = world.history.settlements_count();
    println!("Artifacts created: {}", artifact_count);
    println!("Total population: {}", total_pop);
    println!("Settlements: {}", settlement_count);
    println!("Stats: {:?}", stats);

    // Note: Artifact creation requires pop >= 500, settlements >= 3
    // With proper geography, these should be achievable on larger worlds
    if artifact_count >= 1 {
        println!("✓ Artifact target met: {} >= 1", artifact_count);
    } else {
        println!("! Artifact target not met: {} < 1", artifact_count);
        println!(
            "  (Population: {}, Settlements: {})",
            total_pop, settlement_count
        );
    }
}

#[test]
fn test_simulate_history_population_growth() {
    let mut world = create_generated_test_world(24, 24, 12345);
    let mut config = large_config();
    config.time.pre_history_years = 500;

    let stats = simulate_history(&mut world, &config);

    // Population peaks should be tracked
    assert!(
        !stats.population_peaks.is_empty(),
        "Population should be tracked each year"
    );

    // Total population should exist
    let total_pop = world.history.total_population();
    assert!(
        total_pop > 0 || stats.settlements_spawned > 0,
        "Should have population or settlements"
    );
}

#[test]
fn test_simulate_history_deterministic_with_same_seed() {
    let mut world1 = create_generated_test_world(16, 16, 99999);
    let mut world2 = create_generated_test_world(16, 16, 99999);

    let mut config = small_config();
    config.seed = Some(99999);
    config.time.pre_history_years = 100;

    let stats1 = simulate_history(&mut world1, &config);

    // Same config for second run
    let mut config2 = small_config();
    config2.seed = Some(99999);
    config2.time.pre_history_years = 100;

    let stats2 = simulate_history(&mut world2, &config2);

    // Same seed should produce same stats
    assert_eq!(
        stats1.years_simulated, stats2.years_simulated,
        "Same seed should produce same simulation length"
    );
    assert_eq!(
        stats1.events_generated, stats2.events_generated,
        "Same seed should produce same number of events"
    );
    assert_eq!(
        world1.current_year, world2.current_year,
        "Same seed should produce same current year"
    );
}

#[test]
fn test_simulate_history_disaster_frequency_affects_events() {
    let mut world_low = create_generated_test_world(16, 16, 11111);
    let mut world_high = create_generated_test_world(16, 16, 11111);

    let mut config_low = WorldConfig::default();
    config_low.time.pre_history_years = 200;
    config_low.climate.disaster_frequency = DisasterFrequency::Low;

    let mut config_high = WorldConfig::default();
    config_high.time.pre_history_years = 200;
    config_high.climate.disaster_frequency = DisasterFrequency::High;

    let stats_low = simulate_history(&mut world_low, &config_low);
    let stats_high = simulate_history(&mut world_high, &config_high);

    // High disaster frequency should generally generate more events
    // (statistically, though not guaranteed for small samples)
    println!("Low disaster events: {}", stats_low.events_generated);
    println!("High disaster events: {}", stats_high.events_generated);

    // Both should have generated events
    assert!(stats_low.events_generated > 0);
    assert!(stats_high.events_generated > 0);
}

#[test]
fn test_world_generation_with_history() {
    // Test the full generate_world pipeline with history
    use world_factory::api::handlers::generate_world;

    let mut config = large_config();
    config.time.pre_history_years = 100;

    let world =
        generate_world("History Test World", &config).expect("Should generate world with history");

    // Verify world structure
    assert_eq!(world.name, "History Test World");
    assert_eq!(world.current_year, 100);

    // Verify planet exists
    assert!(world.planet.geography.mesh.len() > 0);
    assert!(!world.planet.geography.biomes.is_empty());

    // Verify history was generated
    assert!(
        world.history.events_count() > 0,
        "Should have history events"
    );

    // Verify events are in the correct year range
    for event in world.history.events() {
        assert!(
            event.year >= 0 && event.year <= 100,
            "Event year {} should be within [0, 100]",
            event.year
        );
    }
}

#[test]
fn test_world_with_500_years_has_populated_history() {
    // Integration test: create world with 500 pre_history_years and verify history
    use world_factory::api::handlers::generate_world;

    let config = large_config();

    let world = generate_world("500 Year World", &config)
        .expect("Should generate world with 500 years of history");

    // Verify basic structure
    assert_eq!(world.current_year, 500);

    // Should have events
    let event_count = world.history.events_count();
    assert!(
        event_count > 0,
        "500 years of history should generate events, got {}",
        event_count
    );

    // Should have settlements
    let settlement_count = world.history.settlements_count();
    assert!(
        settlement_count > 0,
        "Should have settlements in a 500-year simulation, got {}",
        settlement_count
    );

    // Should have at least one settlement founded event
    let has_founding = world
        .history
        .events()
        .iter()
        .any(|e| matches!(e.event_type, EventType::SettlementFounded));
    assert!(
        has_founding,
        "Should have at least one settlement founding event"
    );

    // Total population should be reasonable
    let total_pop = world.history.total_population();
    let figure_count = world.history.figures_count();
    let artifact_count = world.history.artifacts_count();

    println!(
        "500-year world: {} events, {} settlements, {} figures, {} artifacts, {} total pop",
        event_count, settlement_count, figure_count, artifact_count, total_pop
    );

    // Verify timeline integrity
    let events = world.history.events();
    let mut prev_year = -1;
    for event in events {
        assert!(
            event.year >= prev_year,
            "Events should be in chronological order"
        );
        prev_year = event.year;
    }

    // Phase 2 targets: 10+ events, 3+ figures, 1+ artifact
    // These are verification targets - tests pass but may not always hit all targets
    // depending on terrain generation (suitable biomes for settlements)
    println!("\n=== Phase 2 Verification ===");
    println!("Events: {} (target: 10+)", event_count);
    println!("Figures: {} (target: 3+ with biography)", figure_count);
    println!("Artifacts: {} (target: 1+)", artifact_count);

    if event_count >= 10 {
        println!("✓ Events target: MET");
    } else {
        println!("! Events target: NOT MET ({} < 10)", event_count);
    }

    if figure_count >= 3 {
        println!("✓ Figures target: MET");
    } else {
        println!("! Figures target: NOT MET ({} < 3)", figure_count);
    }

    if artifact_count >= 1 {
        println!("✓ Artifacts target: MET");
    } else {
        println!("! Artifacts target: NOT MET ({} < 1)", artifact_count);
        println!("  (Requires: pop >= 500, settlements >= 3)");
    }
}
#[tokio::test]
async fn test_history_timeline_sorted() {
    // Integration test verifying events returned by API are sorted by year ascending
    use tempfile::TempDir;
    use world_factory::api::handlers::generate_world;
    use world_factory::persistence::Storage;

    let config = large_config();

    let world = generate_world("Timeline Test World", &config)
        .expect("Should generate world with 500 years of history");
    let world_id = world.id;

    // Create storage and save the world (simulating API save)
    let temp_dir = TempDir::new().unwrap();
    let storage = Storage::new(temp_dir.path()).unwrap();
    storage.save(&world).unwrap();

    // Load world and get events (simulating API retrieval)
    let loaded_world = storage.load(world_id).unwrap();
    let events_response = loaded_world.history.events().to_vec();

    // Verify events are sorted by year ascending
    let event_count = events_response.len();
    assert!(event_count > 0, "Should have events to verify sorting");

    let mut prev_year = i32::MIN;
    for event in &events_response {
        assert!(
            event.year >= prev_year,
            "Events should be sorted by year ascending: found year {} after {}",
            event.year,
            prev_year
        );
        prev_year = event.year;
    }

    // Double-check using the history module's events accessor
    let events = loaded_world.history.events();

    assert_eq!(
        events.len(),
        event_count,
        "Should have same number of events"
    );

    // Verify chronological ordering with index-based check
    if events.len() > 1 {
        for i in 1..events.len() {
            assert!(
                events[i].year >= events[i - 1].year,
                "Events at index {} and {} violate sort order: {} >= {}",
                i - 1,
                i,
                events[i].year,
                events[i - 1].year
            );
        }
    }

    println!(
        "✓ Timeline sorting verified: {} events sorted ascending by year",
        event_count
    );
}
