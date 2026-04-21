//! Natural wonder types and generation
//!
//! Defines remarkable natural features that can form in the world.

use crate::world::entities::polygon::Point2D;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Types of natural wonders
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WonderType {
    /// Canyon carved by rivers through elevated terrain
    Canyon,
    /// Dramatic waterfall where river crosses elevation drop
    Waterfall,
    /// Highest mountain peak, typically at plate boundary
    MountainPeak,
    /// Coral reef formation in warm coastal waters
    Reef,
    /// Extensive cave system in limestone/mountain regions
    Caves,
    /// Ancient forest with unique character
    AncientForest,
    /// Sacred natural formation
    SacredFormation,
    /// Large freshwater lake
    GreatLake,
    /// Volcanic formation
    Volcano,
    /// Large glacier
    Glacier,
}

impl WonderType {
    /// Display name for the wonder type
    pub fn name(&self) -> &'static str {
        match self {
            WonderType::Canyon => "Canyon",
            WonderType::Waterfall => "Waterfall",
            WonderType::MountainPeak => "Mountain Peak",
            WonderType::Reef => "Coral Reef",
            WonderType::Caves => "Cave System",
            WonderType::AncientForest => "Ancient Forest",
            WonderType::SacredFormation => "Sacred Formation",
            WonderType::GreatLake => "Great Lake",
            WonderType::Volcano => "Volcano",
            WonderType::Glacier => "Glacier",
        }
    }

    /// Brief description of this wonder type
    pub fn description(&self) -> &'static str {
        match self {
            WonderType::Canyon => {
                "A deep, steep-sided valley carved by river erosion through elevated terrain."
            }
            WonderType::Waterfall => {
                "A cascade of water where a river crosses a significant elevation change."
            }
            WonderType::MountainPeak => {
                "The highest peak in the region, often formed at tectonic plate boundaries."
            }
            WonderType::Reef => "A coral reef formation in warm, shallow coastal waters.",
            WonderType::Caves => {
                "An extensive network of natural caves in limestone or volcanic rock."
            }
            WonderType::AncientForest => {
                "An ancient forest with unique character and ecological significance."
            }
            WonderType::SacredFormation => {
                "A natural formation of unusual beauty or significance to inhabitants."
            }
            WonderType::GreatLake => "A massive freshwater lake of exceptional size.",
            WonderType::Volcano => "An active or dormant volcanic mountain.",
            WonderType::Glacier => "A large mass of ice and snow.",
        }
    }
}

/// A natural wonder in the world
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NaturalWonder {
    /// Unique identifier
    pub id: u32,

    /// Name of the wonder
    pub name: String,

    /// Description of the wonder
    pub description: String,

    /// Type of wonder
    pub wonder_type: WonderType,

    /// Polygon IDs that make up this wonder
    pub polygon_ids: Vec<u32>,

    /// Center point of the wonder
    pub center: Point2D,

    /// Bounding box of the wonder region
    pub bounds: BoundingBox2D,

    /// Unique characteristics (e.g., height, depth, length)
    #[serde(default)]
    pub characteristics: WonderCharacteristics,
}

/// Bounding box for wonder regions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundingBox2D {
    pub min: Point2D,
    pub max: Point2D,
}

impl BoundingBox2D {
    /// Create from polygon centroids
    pub fn from_centroids(centroids: &[Point2D]) -> Option<Self> {
        if centroids.is_empty() {
            return None;
        }

        let mut min_x = f64::MAX;
        let mut min_y = f64::MAX;
        let mut max_x = f64::MIN;
        let mut max_y = f64::MIN;

        for c in centroids {
            min_x = min_x.min(c.x);
            min_y = min_y.min(c.y);
            max_x = max_x.max(c.x);
            max_y = max_y.max(c.y);
        }

        Some(Self {
            min: Point2D::new(min_x, min_y),
            max: Point2D::new(max_x, max_y),
        })
    }

    /// Center of bounding box
    pub fn center(&self) -> Point2D {
        self.min.midpoint(self.max)
    }

    /// Width of bounding box
    pub fn width(&self) -> f64 {
        self.max.x - self.min.x
    }

    /// Height of bounding box
    pub fn height(&self) -> f64 {
        self.max.y - self.min.y
    }
}

/// Characteristics of a natural wonder
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WonderCharacteristics {
    /// Maximum elevation (for mountains, canyons)
    #[serde(default)]
    pub max_elevation: Option<f64>,

    /// Depth (for caves, canyons)
    #[serde(default)]
    pub depth: Option<f64>,

    /// Length/span (for canyons, reefs)
    #[serde(default)]
    pub length: Option<f64>,

    /// Area coverage
    #[serde(default)]
    pub area: Option<f64>,

    /// Unique visual feature
    #[serde(default)]
    pub unique_feature: Option<String>,
}

impl NaturalWonder {
    /// Create a new natural wonder
    pub fn new(
        id: u32,
        name: String,
        description: String,
        wonder_type: WonderType,
        polygon_ids: Vec<u32>,
        center: Point2D,
        bounds: BoundingBox2D,
    ) -> Self {
        Self {
            id,
            name,
            description,
            wonder_type,
            polygon_ids,
            center,
            bounds,
            characteristics: WonderCharacteristics::default(),
        }
    }

    /// Get the polygon IDs as a set for fast lookup
    pub fn polygon_set(&self) -> HashSet<u32> {
        self.polygon_ids.iter().cloned().collect()
    }
}

/// Collection of natural wonders
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NaturalWonders {
    /// All natural wonders in the world
    pub wonders: Vec<NaturalWonder>,

    /// Next ID to use for new wonders
    #[serde(skip)]
    next_id: u32,
}

impl NaturalWonders {
    /// Create empty wonders collection
    pub fn new() -> Self {
        Self {
            wonders: Vec::new(),
            next_id: 0,
        }
    }

    /// Add a wonder
    pub fn add_wonder(&mut self, wonder: NaturalWonder) {
        self.wonders.push(wonder);
    }

    /// Get wonder by ID
    pub fn get(&self, id: u32) -> Option<&NaturalWonder> {
        self.wonders.iter().find(|w| w.id == id)
    }

    /// Get wonder by type
    pub fn get_by_type(&self, wonder_type: WonderType) -> Vec<&NaturalWonder> {
        self.wonders
            .iter()
            .filter(|w| w.wonder_type == wonder_type)
            .collect()
    }

    /// Check if any wonder covers a polygon
    pub fn covers_polygon(&self, polygon_id: u32) -> bool {
        self.wonders
            .iter()
            .any(|w| w.polygon_ids.contains(&polygon_id))
    }

    /// Get wonder covering a polygon (if any)
    pub fn wonder_at_polygon(&self, polygon_id: u32) -> Option<&NaturalWonder> {
        self.wonders
            .iter()
            .find(|w| w.polygon_ids.contains(&polygon_id))
    }

    /// Number of wonders
    pub fn len(&self) -> usize {
        self.wonders.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.wonders.is_empty()
    }

    /// Generate next ID
    fn next_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Get all wonder types present
    pub fn types_present(&self) -> Vec<WonderType> {
        let mut types: Vec<WonderType> = self.wonders.iter().map(|w| w.wonder_type).collect();
        types.sort_by_key(|t| t.name());
        types.dedup();
        types
    }
}

/// Pre-defined wonder names by type
pub struct WonderNames;

impl WonderNames {
    /// Canyon names
    pub fn canyon() -> &'static [&'static str] {
        &[
            "The Grand Ravine",
            "Echo Canyon",
            "The Bleeding Gorge",
            "Serpent's Chasm",
            "The Ember Depths",
            "Crystal Gorge",
            "The Whispering Rift",
            "Iron Canyon",
            "The Fallen Kingdom",
            "Sunset Gorge",
        ]
    }

    /// Waterfall names
    pub fn waterfall() -> &'static [&'static str] {
        &[
            "Cascade of Tears",
            "The Silver Veil",
            "Thunder Falls",
            "The Crystal Curtain",
            "Dragon's Breath",
            "Maiden's Plunge",
            "The Frozen Fall",
            "Ember Falls",
            "The Eternal Cascade",
            "Misty Falls",
        ]
    }

    /// Mountain peak names
    pub fn mountain_peak() -> &'static [&'static str] {
        &[
            "The Crown of the World",
            "Mount Ascension",
            "The Shattered Spire",
            "The Titan's Throne",
            "Skybinder Peak",
            "The Last Summit",
            "Thunderpeak",
            "The World Heart",
            "Everwatch",
            "The Celestial Crown",
        ]
    }

    /// Reef names
    pub fn reef() -> &'static [&'static str] {
        &[
            "The Azure Garden",
            "Coral Crown",
            "The Sunken Rainbow",
            "Tideweaver Reef",
            "The Sapphire Maze",
            "Emerald Shelf",
            "The Crystal Reef",
            "The Dancing Sands",
            "Wavebinder Atoll",
            "The Forgotten Garden",
        ]
    }

    /// Cave system names
    pub fn caves() -> &'static [&'static str] {
        &[
            "The Echoing Deep",
            "The Crystal Labyrinth",
            "The Endless Dark",
            "Whisper Caves",
            "The Stone Heart",
            "The Forgotten Depths",
            "Shadow Caverns",
            "The Dreaming Wells",
            "Rime Caverns",
            "The Drowned Caverns",
        ]
    }

    /// Ancient forest names
    pub fn ancient_forest() -> &'static [&'static str] {
        &[
            "The Eternal Grove",
            "Whisperwood",
            "The Ancient Mother",
            "The Dreaming Forest",
            "Heartwood",
            "The Silver Trees",
            "The First Forest",
            "The Weeping Woods",
            "The Verdant Cathedral",
            "The Last Wildwood",
        ]
    }

    /// Sacred formation names
    pub fn sacred_formation() -> &'static [&'static str] {
        &[
            "The Sacred Stone",
            "The Twin Pillars",
            "The Ancient Throne",
            "The Speaking Rock",
            "The Moon Altar",
            "The Spirit's Rest",
            "The Eternal Flame Stone",
            "The Weeping Stone",
            "The Starfall Monument",
            "The Harmony Stones",
        ]
    }

    /// Great lake names
    pub fn great_lake() -> &'static [&'static str] {
        &[
            "Lake Eternal",
            "The Inner Sea",
            "Mirror Lake",
            "The Sapphire Expanse",
            "Lake of Stars",
            "The Tranquil Deep",
            "The Silver Lake",
            "Crystal Lake",
            "The Dreaming Waters",
            "The Great Quiet Lake",
        ]
    }

    /// Volcano names
    pub fn volcano() -> &'static [&'static str] {
        &[
            "Mount Ashenheart",
            "The Sleeping Giant",
            "The Ember Crown",
            "Volcano of Whispers",
            "The Fire Throne",
            "Iron Mountain",
            "The Burning Peak",
            "Scorch Mountain",
            "The Eternal Flame",
            "Mount Ember",
        ]
    }

    /// Glacier names
    pub fn glacier() -> &'static [&'static str] {
        &[
            "The Endless White",
            "The Frozen River",
            "The Glacier's Heart",
            "Ice Mother",
            "The White Desert",
            "The Eternal Ice",
            "Crystal Glacier",
            "The Frozen Throne",
            "The Pale Mass",
            "The Shimmering Ice",
        ]
    }

    /// Get a random name for a wonder type
    pub fn get_name(wonder_type: WonderType, rng: &mut impl rand::Rng) -> String {
        let names: &[&'static str] = match wonder_type {
            WonderType::Canyon => Self::canyon(),
            WonderType::Waterfall => Self::waterfall(),
            WonderType::MountainPeak => Self::mountain_peak(),
            WonderType::Reef => Self::reef(),
            WonderType::Caves => Self::caves(),
            WonderType::AncientForest => Self::ancient_forest(),
            WonderType::SacredFormation => Self::sacred_formation(),
            WonderType::GreatLake => Self::great_lake(),
            WonderType::Volcano => Self::volcano(),
            WonderType::Glacier => Self::glacier(),
        };
        names[rng.gen_range(0..names.len())].to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wonder_creation() {
        let wonder = NaturalWonder::new(
            0,
            "Test Wonder".to_string(),
            "A test wonder".to_string(),
            WonderType::MountainPeak,
            vec![1, 2, 3],
            Point2D::new(0.5, 0.5),
            BoundingBox2D {
                min: Point2D::new(0.4, 0.4),
                max: Point2D::new(0.6, 0.6),
            },
        );

        assert_eq!(wonder.polygon_ids.len(), 3);
        assert!(wonder.polygon_set().contains(&2));
    }

    #[test]
    fn test_natural_wonders_collection() {
        let mut wonders = NaturalWonders::new();

        let wonder = NaturalWonder::new(
            0,
            "Test".to_string(),
            "Test".to_string(),
            WonderType::Canyon,
            vec![1],
            Point2D::new(0.5, 0.5),
            BoundingBox2D {
                min: Point2D::new(0.5, 0.5),
                max: Point2D::new(0.5, 0.5),
            },
        );

        wonders.add_wonder(wonder);
        assert_eq!(wonders.len(), 1);
        assert!(wonders.covers_polygon(1));
        assert!(!wonders.covers_polygon(2));
    }

    #[test]
    fn test_bounding_box() {
        let centroids = vec![
            Point2D::new(0.0, 0.0),
            Point2D::new(1.0, 1.0),
            Point2D::new(0.5, 0.5),
        ];
        let bb = BoundingBox2D::from_centroids(&centroids).unwrap();
        assert!((bb.width() - 1.0).abs() < 1e-6);
        assert!((bb.height() - 1.0).abs() < 1e-6);
    }
}
