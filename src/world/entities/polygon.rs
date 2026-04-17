//! Polygon and mesh types for world representation
//!
//! Uses Voronoi-based representation as described in SPEC.md Section 3.A.1

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A 2D point with x,y coordinates
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

impl Point2D {
    /// Create a new point
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Distance to another point
    pub fn distance_to(self, other: Point2D) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    /// Squared distance (avoids sqrt for comparisons)
    pub fn distance_squared_to(self, other: Point2D) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }

    /// Linear interpolation between two points
    pub fn lerp(self, other: Point2D, t: f64) -> Point2D {
        Point2D {
            x: self.x + (other.x - self.x) * t,
            y: self.y + (other.y - self.y) * t,
        }
    }

    /// Midpoint between two points
    pub fn midpoint(self, other: Point2D) -> Point2D {
        self.lerp(other, 0.5)
    }

    /// Add two points
    pub fn add(self, other: Point2D) -> Point2D {
        Point2D {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    /// Subtract two points
    pub fn subtract(self, other: Point2D) -> Point2D {
        Point2D {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    /// Scale a point
    pub fn scale(self, factor: f64) -> Point2D {
        Point2D {
            x: self.x * factor,
            y: self.y * factor,
        }
    }

    /// Dot product
    pub fn dot(self, other: Point2D) -> f64 {
        self.x * other.x + self.y * other.y
    }

    /// Cross product (z-component of 2D cross)
    pub fn cross(self, other: Point2D) -> f64 {
        self.x * other.y - self.y * other.x
    }

    /// Magnitude (length) of vector from origin to point
    pub fn magnitude(self) -> f64 {
        self.distance_to(Point2D::ORIGIN)
    }

    /// Normalize to unit vector
    pub fn normalize(self) -> Point2D {
        let mag = self.magnitude();
        if mag == 0.0 {
            Point2D::ORIGIN
        } else {
            self.scale(1.0 / mag)
        }
    }

    /// Angle from origin to point (radians)
    pub fn angle(self) -> f64 {
        self.y.atan2(self.x)
    }

    /// Rotate point by angle (radians)
    pub fn rotate(self, angle: f64) -> Point2D {
        let cos = angle.cos();
        let sin = angle.sin();
        Point2D {
            x: self.x * cos - self.y * sin,
            y: self.x * sin + self.y * cos,
        }
    }

    /// Convert from (row, col) grid coordinates to normalized point
    pub fn from_grid(col: u32, row: u32, width: u32, height: u32) -> Self {
        Point2D {
            x: (col as f64 + 0.5) / width as f64,
            y: (row as f64 + 0.5) / height as f64,
        }
    }
}

impl Point2D {
    pub const ORIGIN: Point2D = Point2D { x: 0.0, y: 0.0 };

    /// Origin point (0, 0)
    pub fn origin() -> Self {
        Self::ORIGIN
    }

    /// Check if point is within bounds [0, 1] x [0, 1]
    pub fn is_in_unit_bounds(self) -> bool {
        self.x >= 0.0 && self.x <= 1.0 && self.y >= 0.0 && self.y <= 1.0
    }

    /// Clamp to bounds [0, 1] x [0, 1]
    pub fn clamp_to_unit_bounds(self) -> Point2D {
        Point2D {
            x: self.x.clamp(0.0, 1.0),
            y: self.y.clamp(0.0, 1.0),
        }
    }
}

impl Default for Point2D {
    fn default() -> Self {
        Self::ORIGIN
    }
}

impl std::ops::Add for Point2D {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        self.add(other)
    }
}

impl std::ops::Sub for Point2D {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self.subtract(other)
    }
}

impl std::ops::Mul<f64> for Point2D {
    type Output = Self;
    fn mul(self, factor: f64) -> Self {
        self.scale(factor)
    }
}

impl std::ops::Div<f64> for Point2D {
    type Output = Self;
    fn div(self, factor: f64) -> Self {
        self.scale(1.0 / factor)
    }
}

impl std::fmt::Display for Point2D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({:.4}, {:.4})", self.x, self.y)
    }
}

/// Axis-aligned bounding box
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BoundingBox {
    pub min: Point2D,
    pub max: Point2D,
}

impl BoundingBox {
    /// Create a new bounding box from two corner points
    pub fn new(min: Point2D, max: Point2D) -> Self {
        Self { min, max }
    }

    /// Create bounding box that contains all given points
    pub fn from_points(points: &[Point2D]) -> Option<Self> {
        if points.is_empty() {
            return None;
        }
        let mut min_x = f64::MAX;
        let mut min_y = f64::MAX;
        let mut max_x = f64::MIN;
        let mut max_y = f64::MIN;

        for p in points {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }

        Some(Self {
            min: Point2D::new(min_x, min_y),
            max: Point2D::new(max_x, max_y),
        })
    }

    /// Create unit bounding box [0, 1] x [0, 1]
    pub fn unit() -> Self {
        Self {
            min: Point2D::ORIGIN,
            max: Point2D::new(1.0, 1.0),
        }
    }

    /// Width of bounding box
    pub fn width(&self) -> f64 {
        self.max.x - self.min.x
    }

    /// Height of bounding box
    pub fn height(&self) -> f64 {
        self.max.y - self.min.y
    }

    /// Area of bounding box
    pub fn area(&self) -> f64 {
        self.width() * self.height()
    }

    /// Check if a point is inside the bounding box
    pub fn contains(&self, point: Point2D) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
    }

    /// Check if this box intersects another
    pub fn intersects(&self, other: &BoundingBox) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
    }

    /// Get the center of the bounding box
    pub fn center(&self) -> Point2D {
        self.min.midpoint(self.max)
    }

    /// Expand bounding box by a margin
    pub fn expand(&self, margin: f64) -> Self {
        Self {
            min: Point2D::new(self.min.x - margin, self.min.y - margin),
            max: Point2D::new(self.max.x + margin, self.max.y + margin),
        }
    }

    /// Union with another bounding box
    pub fn union(&self, other: &BoundingBox) -> Self {
        Self {
            min: Point2D::new(self.min.x.min(other.min.x), self.min.y.min(other.min.y)),
            max: Point2D::new(self.max.x.max(other.max.x), self.max.y.max(other.max.y)),
        }
    }

    /// Intersection with another bounding box
    pub fn intersection(&self, other: &BoundingBox) -> Option<Self> {
        if !self.intersects(other) {
            return None;
        }
        Some(Self {
            min: Point2D::new(self.min.x.max(other.min.x), self.min.y.max(other.min.y)),
            max: Point2D::new(self.max.x.min(other.max.x), self.max.y.min(other.max.y)),
        })
    }
}

impl Default for BoundingBox {
    fn default() -> Self {
        Self::unit()
    }
}

/// A polygon in the Voronoi mesh
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Polygon {
    /// Unique identifier
    pub id: u32,

    /// Vertices in order (counter-clockwise)
    pub vertices: Vec<Point2D>,

    /// Centroid of the polygon
    pub centroid: Point2D,

    /// Neighbor polygon IDs
    pub neighbors: Vec<u32>,

    /// Elevation (0.0 = sea level, 1.0 = highest mountain)
    #[serde(default)]
    pub elevation: f64,

    /// Moisture/precipitation level (0.0 = arid, 1.0 = wet)
    #[serde(default)]
    pub moisture: f64,

    /// Temperature (0.0 = cold, 1.0 = hot)
    #[serde(default)]
    pub temperature: f64,

    /// Drainage (water flow through this polygon)
    #[serde(default)]
    pub drainage: f64,

    /// Which tectonic plate this polygon belongs to
    #[serde(default)]
    pub plate_id: Option<u32>,

    /// Is this polygon on a plate boundary
    #[serde(default)]
    pub is_boundary: bool,

    /// Is this an ocean polygon
    #[serde(default)]
    pub is_ocean: bool,

    /// Is this a coastal polygon
    #[serde(default)]
    pub is_coast: bool,

    /// Is this an inland lake polygon
    #[serde(default)]
    pub is_lake: bool,

    /// River volume (0 if no river)
    #[serde(default)]
    pub river_volume: f64,

    /// Distance from coastline (for elevation calculation)
    #[serde(default)]
    pub distance_from_coast: f64,
}

impl Polygon {
    /// Create a new polygon with given vertices
    pub fn new(id: u32, vertices: Vec<Point2D>) -> Self {
        let centroid = Self::calculate_centroid(&vertices);
        Self {
            id,
            vertices,
            centroid,
            neighbors: Vec::new(),
            elevation: 0.0,
            moisture: 0.0,
            temperature: 0.0,
            drainage: 0.0,
            plate_id: None,
            is_boundary: false,
            is_ocean: false,
            is_coast: false,
            is_lake: false,
            river_volume: 0.0,
            distance_from_coast: 0.0,
        }
    }

    /// Calculate the centroid of a polygon given its vertices
    pub fn calculate_centroid(vertices: &[Point2D]) -> Point2D {
        if vertices.is_empty() {
            return Point2D::ORIGIN;
        }
        if vertices.len() == 1 {
            return vertices[0];
        }
        if vertices.len() == 2 {
            return vertices[0].midpoint(vertices[1]);
        }

        // Calculate centroid using signed area method
        let mut area = 0.0;
        let mut cx = 0.0;
        let mut cy = 0.0;

        for i in 0..vertices.len() {
            let j = (i + 1) % vertices.len();
            let cross = vertices[i].cross(vertices[j]);
            area += cross;
            cx += (vertices[i].x + vertices[j].x) * cross;
            cy += (vertices[i].y + vertices[j].y) * cross;
        }

        area *= 0.5;
        if area.abs() < 1e-10 {
            // Degenerate polygon, return average of vertices
            let sum = vertices.iter().fold(Point2D::ORIGIN, |acc, p| acc.add(*p));
            return sum.scale(1.0 / vertices.len() as f64);
        }

        cx /= 6.0 * area;
        cy /= 6.0 * area;

        Point2D::new(cx, cy)
    }

    /// Calculate the area of the polygon
    pub fn area(&self) -> f64 {
        if self.vertices.len() < 3 {
            return 0.0;
        }

        let mut area = 0.0;
        for i in 0..self.vertices.len() {
            let j = (i + 1) % self.vertices.len();
            area += self.vertices[i].cross(self.vertices[j]);
        }
        area.abs() * 0.5
    }

    /// Calculate the perimeter of the polygon
    pub fn perimeter(&self) -> f64 {
        if self.vertices.len() < 2 {
            return 0.0;
        }

        let mut perimeter = 0.0;
        for i in 0..self.vertices.len() {
            let j = (i + 1) % self.vertices.len();
            perimeter += self.vertices[i].distance_to(self.vertices[j]);
        }
        perimeter
    }

    /// Calculate the bounding box of the polygon
    pub fn bounding_box(&self) -> BoundingBox {
        BoundingBox::from_points(&self.vertices).unwrap_or_default()
    }

    /// Check if a point is inside this polygon
    pub fn contains_point(&self, point: Point2D) -> bool {
        // Ray casting algorithm
        let mut inside = false;
        let n = self.vertices.len();

        let mut j = n - 1;
        for i in 0..n {
            let vi = &self.vertices[i];
            let vj = &self.vertices[j];

            if ((vi.y > point.y) != (vj.y > point.y))
                && (point.x < (vj.x - vi.x) * (point.y - vi.y) / (vj.y - vi.y) + vi.x)
            {
                inside = !inside;
            }
            j = i;
        }

        inside
    }

    /// Get the edge between this polygon and a neighbor
    pub fn get_edge_to(&self, neighbor_id: u32) -> Option<(Point2D, Point2D)> {
        if !self.neighbors.contains(&neighbor_id) {
            return None;
        }

        // Find the two vertices that share the edge
        // This is a simplified version; proper implementation needs edge tracking
        None
    }

    /// Calculate the border length with another polygon
    pub fn border_length_with(&self, _other_id: u32, _other_vertices: &[Point2D]) -> f64 {
        // Find shared edge vertices and calculate length
        // This is a simplified placeholder
        0.0
    }

    /// Add a neighbor
    pub fn add_neighbor(&mut self, neighbor_id: u32) {
        if !self.neighbors.contains(&neighbor_id) {
            self.neighbors.push(neighbor_id);
        }
    }

    /// Check if polygon is coastal (land adjacent to ocean)
    pub fn is_coastal(&self) -> bool {
        !self.is_ocean
            && self
                .neighbors
                .iter()
                .any(|n| *n == self.id || self.is_ocean)
    }
}

/// A mesh of Voronoi polygons representing the world
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolygonMesh {
    /// All polygons in the mesh
    pub polygons: Vec<Polygon>,

    /// World dimensions
    pub width: u32,
    pub height: u32,

    /// Bounding box of the mesh
    pub bounds: BoundingBox,

    /// Map from polygon ID to index in polygons vector
    #[serde(skip)]
    id_to_index: BTreeMap<u32, usize>,
}

impl PolygonMesh {
    /// Create a new empty mesh
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            polygons: Vec::new(),
            width,
            height,
            bounds: BoundingBox::unit(),
            id_to_index: BTreeMap::new(),
        }
    }

    /// Build the ID to index map
    pub fn build_index(&mut self) {
        self.id_to_index.clear();
        for (i, poly) in self.polygons.iter().enumerate() {
            self.id_to_index.insert(poly.id, i);
        }
    }

    /// Get polygon by ID
    pub fn get(&self, id: u32) -> Option<&Polygon> {
        self.id_to_index
            .get(&id)
            .and_then(|&i| self.polygons.get(i))
    }

    /// Get polygon by ID (mutable)
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Polygon> {
        self.id_to_index
            .get(&id)
            .and_then(|&i| self.polygons.get_mut(i))
    }

    /// Get polygon by index
    pub fn get_by_index(&self, index: usize) -> Option<&Polygon> {
        self.polygons.get(index)
    }

    /// Add a polygon to the mesh
    pub fn add_polygon(&mut self, polygon: Polygon) {
        let id = polygon.id;
        self.polygons.push(polygon);
        self.id_to_index.insert(id, self.polygons.len() - 1);
    }

    /// Number of polygons
    pub fn len(&self) -> usize {
        self.polygons.len()
    }

    /// Check if mesh is empty
    pub fn is_empty(&self) -> bool {
        self.polygons.is_empty()
    }

    /// Get all polygon IDs
    pub fn polygon_ids(&self) -> Vec<u32> {
        self.polygons.iter().map(|p| p.id).collect()
    }

    /// Find polygon containing a point
    pub fn find_polygon_at_point(&self, point: Point2D) -> Option<&Polygon> {
        // First check by bounding box, then by point-in-polygon test
        for poly in &self.polygons {
            if poly.bounding_box().contains(point) && poly.contains_point(point) {
                return Some(poly);
            }
        }
        None
    }

    /// Get neighboring polygons
    pub fn get_neighbors(&self, polygon_id: u32) -> Vec<&Polygon> {
        self.get(polygon_id)
            .map(|p| {
                p.neighbors
                    .iter()
                    .filter_map(|&nid| self.get(nid))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get coastline polygons
    pub fn get_coastline(&self) -> Vec<&Polygon> {
        self.polygons.iter().filter(|p| p.is_coast).collect()
    }

    /// Get ocean polygons
    pub fn get_oceans(&self) -> Vec<&Polygon> {
        self.polygons.iter().filter(|p| p.is_ocean).collect()
    }

    /// Calculate average elevation
    pub fn average_elevation(&self) -> f64 {
        if self.polygons.is_empty() {
            return 0.0;
        }
        let sum: f64 = self.polygons.iter().map(|p| p.elevation).sum();
        sum / self.polygons.len() as f64
    }

    /// Get polygons sorted by elevation
    pub fn polygons_by_elevation(&self) -> Vec<&Polygon> {
        let mut polygons: Vec<&Polygon> = self.polygons.iter().collect();
        polygons.sort_by(|a, b| a.elevation.partial_cmp(&b.elevation).unwrap());
        polygons
    }
}

impl Default for PolygonMesh {
    fn default() -> Self {
        Self::new(32, 32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_distance() {
        let p1 = Point2D::new(0.0, 0.0);
        let p2 = Point2D::new(3.0, 4.0);
        assert!((p1.distance_to(p2) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn test_bounding_box() {
        let points = vec![
            Point2D::new(0.0, 0.0),
            Point2D::new(1.0, 1.0),
            Point2D::new(0.5, 0.5),
        ];
        let bb = BoundingBox::from_points(&points).unwrap();
        assert!((bb.width() - 1.0).abs() < 1e-6);
        assert!((bb.height() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_polygon_centroid() {
        // Triangle
        let vertices = vec![
            Point2D::new(0.0, 0.0),
            Point2D::new(1.0, 0.0),
            Point2D::new(0.5, 1.0),
        ];
        let centroid = Polygon::calculate_centroid(&vertices);
        assert!((centroid.x - 0.5).abs() < 1e-6);
        assert!((centroid.y - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn test_polygon_area() {
        let mut poly = Polygon::new(
            0,
            vec![
                Point2D::new(0.0, 0.0),
                Point2D::new(1.0, 0.0),
                Point2D::new(0.5, 1.0),
            ],
        );
        poly.centroid = Polygon::calculate_centroid(&poly.vertices);
        let area = poly.area();
        assert!((area - 0.5).abs() < 1e-6);
    }
}
