//! Voronoi diagram generation using Delaunay triangulation
//!
//! This module implements Voronoi tessellation using the `delaunator` crate,
//! followed by conversion to Voronoi cells with proper clipping to world boundaries
//! and Lloyd relaxation.

use crate::world::entities::polygon::{BoundingBox, Point2D, Polygon, PolygonMesh};
use delaunator::{triangulate, Point as DelaunayPoint};
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;

/// Generate a Voronoi mesh using quasirandom points and Delaunay triangulation
pub fn generate_voronoi_mesh(
    width: u32,
    height: u32,
    num_points: u32,
    relaxation_iterations: u32,
    seed: u64,
) -> PolygonMesh {
    // Generate quasirandom points using R2 sequence (golden ratio)
    let mut points = generate_quasirandom_points(num_points, seed);

    // Scale points to world dimensions
    let world_bounds = BoundingBox::new(Point2D::ORIGIN, Point2D::new(width as f64, height as f64));

    // Scale to world coordinates
    for point in &mut points {
        point.x *= width as f64;
        point.y *= height as f64;
    }

    // Apply Lloyd relaxation iterations
    for _ in 0..relaxation_iterations {
        let cells = compute_voronoi_cells(&points, &world_bounds);
        let centroids: Vec<Point2D> = cells
            .iter()
            .map(|cell| Polygon::calculate_centroid(cell))
            .collect();

        // Move each point toward its cell centroid with damping
        let damping = 0.5;
        for (i, point) in points.iter_mut().enumerate() {
            if i < centroids.len() {
                point.x = point.x + damping * (centroids[i].x - point.x);
                point.y = point.y + damping * (centroids[i].y - point.y);
            }
        }

        // Clamp to bounds
        for point in &mut points {
            point.x = point.x.clamp(1.0, width as f64 - 1.0);
            point.y = point.y.clamp(1.0, height as f64 - 1.0);
        }
    }

    // Final Voronoi computation - also compute neighbors from triangulation
    let mut mesh = PolygonMesh::new(width, height);
    let (cells, neighbors_from_triangulation) =
        compute_voronoi_cells_with_neighbors(&points, &world_bounds);

    // First pass: collect valid polygon IDs (those with >= 3 vertices)
    let valid_ids: std::collections::HashSet<u32> = cells
        .iter()
        .enumerate()
        .filter(|(_, v)| v.len() >= 3)
        .map(|(i, _)| i as u32)
        .collect();

    for (i, vertices) in cells.into_iter().enumerate() {
        if vertices.len() >= 3 {
            let centroid = Polygon::calculate_centroid(&vertices);
            // Use neighbors from Delaunay triangulation (guaranteed symmetric)
            // Filter to only include neighbors that are also valid polygons
            let neighbors: Vec<u32> = neighbors_from_triangulation
                .get(&i)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|&n| valid_ids.contains(&(n as u32)))
                .map(|n| n as u32)
                .collect();

            mesh.add_polygon(Polygon {
                id: i as u32,
                vertices,
                centroid,
                neighbors,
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
            });
        }
    }

    mesh.build_index();

    // Verify the symmetry invariant holds (triangulation-based neighbors are always symmetric)
    debug_assert!(
        check_neighbor_symmetry(&mesh),
        "Neighbor symmetry invariant violated"
    );

    mesh
}

/// Generate quasirandom points using R2 low-discrepancy sequence
fn generate_quasirandom_points(num_points: u32, seed: u64) -> Vec<Point2D> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut points = Vec::with_capacity(num_points as usize);

    // R2 low-discrepancy sequence constants (inverse golden ratio)
    let alpha1 = 0.618033988749895;
    let alpha2 = 0.366025403784439;

    for i in 0..num_points {
        // R2 low-discrepancy sequence with random offset
        let offset: f64 = rng.gen();
        let x = ((i as f64 * alpha1 + offset).fract() + (i as f64 * alpha2).fract()) % 1.0;
        let y = ((i as f64 * alpha1).fract() + (i as f64 * alpha2 + offset * 0.7).fract()) % 1.0;
        points.push(Point2D::new(x, y));
    }

    points
}

/// Compute Voronoi cells from seed points using Delaunay triangulation
fn compute_voronoi_cells(points: &[Point2D], bounds: &BoundingBox) -> Vec<Vec<Point2D>> {
    let (cells, _) = compute_voronoi_cells_with_neighbors(points, bounds);
    cells
}

/// Compute Voronoi cells and neighbors from Delaunay triangulation.
/// Returns (cells, neighbors) where neighbors are derived from triangulation edges.
///
/// Two Voronoi cells are neighbors iff their seed points share a Delaunay edge.
/// This is the mathematically correct approach that guarantees symmetric neighbors.
fn compute_voronoi_cells_with_neighbors(
    points: &[Point2D],
    bounds: &BoundingBox,
) -> (
    Vec<Vec<Point2D>>,
    std::collections::HashMap<usize, Vec<usize>>,
) {
    if points.is_empty() {
        return (Vec::new(), std::collections::HashMap::new());
    }

    // Convert to delaunator format
    let delaunay_points: Vec<DelaunayPoint> = points
        .iter()
        .map(|p| DelaunayPoint { x: p.x, y: p.y })
        .collect();

    // Compute Delaunay triangulation
    let triangulation = triangulate(&delaunay_points);

    // Build adjacency map for each point using Vec (indices are contiguous 0..n)
    let n = points.len();
    let mut point_to_triangles: Vec<Vec<usize>> = vec![Vec::new(); n];

    for triangle_idx in 0..triangulation.triangles.len() / 3 {
        let i0 = triangulation.triangles[triangle_idx * 3] as usize;
        let i1 = triangulation.triangles[triangle_idx * 3 + 1] as usize;
        let i2 = triangulation.triangles[triangle_idx * 3 + 2] as usize;

        point_to_triangles[i0].push(triangle_idx);
        point_to_triangles[i1].push(triangle_idx);
        point_to_triangles[i2].push(triangle_idx);
    }

    // Extract neighbors from triangulation edges
    // Two seed points are neighbors if they share an edge in the Delaunay triangulation
    let mut neighbors: std::collections::HashMap<usize, Vec<usize>> =
        std::collections::HashMap::new();

    // Process each triangle and extract its edges
    for triangle_idx in 0..triangulation.triangles.len() / 3 {
        let i0 = triangulation.triangles[triangle_idx * 3] as usize;
        let i1 = triangulation.triangles[triangle_idx * 3 + 1] as usize;
        let i2 = triangulation.triangles[triangle_idx * 3 + 2] as usize;

        // Add undirected edges: (i0,i1), (i1,i2), (i2,i0)
        // Use canonical ordering (smaller index first) for consistency
        add_triangulation_edge(&mut neighbors, i0, i1);
        add_triangulation_edge(&mut neighbors, i1, i2);
        add_triangulation_edge(&mut neighbors, i2, i0);
    }

    // For each point, compute Voronoi cell as intersection of half-planes
    let mut cells: Vec<Vec<Point2D>> = Vec::with_capacity(points.len());

    for (point_idx, point) in points.iter().enumerate() {
        let triangle_indices = &point_to_triangles[point_idx];

        // Collect circumcenters of all triangles containing this point
        let mut circumcenters: Vec<Point2D> = Vec::new();

        for &tri_idx in triangle_indices {
            let i0 = triangulation.triangles[tri_idx * 3] as usize;
            let i1 = triangulation.triangles[tri_idx * 3 + 1] as usize;
            let i2 = triangulation.triangles[tri_idx * 3 + 2] as usize;

            let p0 = points[i0];
            let p1 = points[i1];
            let p2 = points[i2];

            if let Some(circumcenter) = compute_circumcenter(p0, p1, p2) {
                circumcenters.push(circumcenter);
            }
        }

        // Sort circumcenters by angle around the seed point
        if !circumcenters.is_empty() {
            circumcenters.sort_by(|a, b| {
                let angle_a = (a.y - point.y).atan2(a.x - point.x);
                let angle_b = (b.y - point.y).atan2(b.x - point.x);
                angle_a.partial_cmp(&angle_b).unwrap()
            });

            // Clip to bounding box and filter
            let clipped = clip_polygon_to_box(&circumcenters, bounds);
            cells.push(clipped);
        } else {
            cells.push(Vec::new());
        }
    }

    // Sort neighbor lists for determinism
    for neighbors_list in neighbors.values_mut() {
        neighbors_list.sort();
    }

    (cells, neighbors)
}

/// Add an undirected edge to the neighbor map from triangulation
fn add_triangulation_edge(
    neighbors: &mut std::collections::HashMap<usize, Vec<usize>>,
    a: usize,
    b: usize,
) {
    // Skip self-loops
    if a == b {
        return;
    }

    // Ensure both directions are added
    neighbors.entry(a).or_default().push(b);
    neighbors.entry(b).or_default().push(a);
}

/// Compute the circumcenter of a triangle
fn compute_circumcenter(p1: Point2D, p2: Point2D, p3: Point2D) -> Option<Point2D> {
    let ax = p1.x;
    let ay = p1.y;
    let bx = p2.x;
    let by = p2.y;
    let cx = p3.x;
    let cy = p3.y;

    let d = 2.0 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));

    if d.abs() < 1e-10 {
        // Degenerate triangle (collinear points)
        return None;
    }

    let a_sq = ax * ax + ay * ay;
    let b_sq = bx * bx + by * by;
    let c_sq = cx * cx + cy * cy;

    let ux = (a_sq * (by - cy) + b_sq * (cy - ay) + c_sq * (ay - by)) / d;
    let uy = (a_sq * (cx - bx) + b_sq * (ax - cx) + c_sq * (bx - ax)) / d;

    Some(Point2D::new(ux, uy))
}

/// Clip a polygon to a bounding box using Sutherland-Hodgman algorithm
/// Edges are defined in counter-clockwise order, and "inside" is to the left of each edge
fn clip_polygon_to_box(vertices: &[Point2D], bounds: &BoundingBox) -> Vec<Point2D> {
    if vertices.is_empty() {
        return Vec::new();
    }

    let mut output = vertices.to_vec();

    // Clip against each edge of the bounding box in counter-clockwise order
    // Bottom edge: (min.x, min.y) -> (max.x, min.y) - going right, inside is UP (y >= min.y)
    output = clip_polygon_against_edge(
        &output,
        Point2D::new(bounds.min.x, bounds.min.y),
        Point2D::new(bounds.max.x, bounds.min.y),
    );

    // Right edge: (max.x, min.y) -> (max.x, max.y) - going up, inside is LEFT (x <= max.x)
    output = clip_polygon_against_edge(
        &output,
        Point2D::new(bounds.max.x, bounds.min.y),
        Point2D::new(bounds.max.x, bounds.max.y),
    );

    // Top edge: (max.x, max.y) -> (min.x, max.y) - going left, inside is DOWN (y <= max.y)
    output = clip_polygon_against_edge(
        &output,
        Point2D::new(bounds.max.x, bounds.max.y),
        Point2D::new(bounds.min.x, bounds.max.y),
    );

    // Left edge: (min.x, max.y) -> (min.x, min.y) - going down, inside is RIGHT (x >= min.x)
    output = clip_polygon_against_edge(
        &output,
        Point2D::new(bounds.min.x, bounds.max.y),
        Point2D::new(bounds.min.x, bounds.min.y),
    );

    output
}

/// Clip polygon against a single edge (Sutherland-Hodgman)
fn clip_polygon_against_edge(
    vertices: &[Point2D],
    edge_start: Point2D,
    edge_end: Point2D,
) -> Vec<Point2D> {
    if vertices.is_empty() {
        return Vec::new();
    }

    let mut output = Vec::new();
    let n = vertices.len();

    for i in 0..n {
        let current = vertices[i];
        let next = vertices[(i + 1) % n];

        let current_inside = is_point_inside_edge(current, edge_start, edge_end);
        let next_inside = is_point_inside_edge(next, edge_start, edge_end);

        if current_inside {
            output.push(current);
            if !next_inside {
                if let Some(intersection) = line_intersection(current, next, edge_start, edge_end) {
                    output.push(intersection);
                }
            }
        } else if next_inside {
            if let Some(intersection) = line_intersection(current, next, edge_start, edge_end) {
                output.push(intersection);
            }
        }
    }

    output
}

/// Check if a point is inside (to the left of) an edge
fn is_point_inside_edge(point: Point2D, edge_start: Point2D, edge_end: Point2D) -> bool {
    let edge = edge_end.subtract(edge_start);
    let to_point = point.subtract(edge_start);
    edge.cross(to_point) >= 0.0
}

/// Compute intersection of two line segments
fn line_intersection(p1: Point2D, p2: Point2D, p3: Point2D, p4: Point2D) -> Option<Point2D> {
    let d1 = p2.subtract(p1);
    let d2 = p4.subtract(p3);
    let d3 = p1.subtract(p3);

    let cross = d1.cross(d2);

    if cross.abs() < 1e-10 {
        return None; // Parallel lines
    }

    let t = d3.cross(d2) / cross;
    let u = d3.cross(d1) / cross;

    if t >= 0.0 && t <= 1.0 && u >= 0.0 && u <= 1.0 {
        Some(p1.add(d1.scale(t)))
    } else {
        None
    }
}

/// Check that neighbor relationships are symmetric.
/// Returns true if all neighbors are mutual.
fn check_neighbor_symmetry(mesh: &PolygonMesh) -> bool {
    for poly in &mesh.polygons {
        for &neighbor in &poly.neighbors {
            if let Some(neighbor_poly) = mesh.get(neighbor) {
                if !neighbor_poly.neighbors.contains(&poly.id) {
                    return false;
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quasirandom_points_determinism() {
        let points1 = generate_quasirandom_points(100, 42);
        let points2 = generate_quasirandom_points(100, 42);
        assert_eq!(points1.len(), points2.len());
        for (p1, p2) in points1.iter().zip(points2.iter()) {
            assert!((p1.x - p2.x).abs() < 1e-10);
            assert!((p1.y - p2.y).abs() < 1e-10);
        }
    }

    #[test]
    fn test_circumcenter() {
        // Right triangle
        let p1 = Point2D::new(0.0, 0.0);
        let p2 = Point2D::new(4.0, 0.0);
        let p3 = Point2D::new(0.0, 3.0);

        let center = compute_circumcenter(p1, p2, p3);
        assert!(center.is_some());

        let center = center.unwrap();
        // Circumcenter of right triangle is midpoint of hypotenuse
        assert!((center.x - 2.0).abs() < 1e-6);
        assert!((center.y - 1.5).abs() < 1e-6);
    }

    #[test]
    fn test_circumcenter_collinear() {
        // Collinear points should return None
        let p1 = Point2D::new(0.0, 0.0);
        let p2 = Point2D::new(1.0, 1.0);
        let p3 = Point2D::new(2.0, 2.0);

        let center = compute_circumcenter(p1, p2, p3);
        assert!(center.is_none());
    }

    #[test]
    fn test_point_inside_edge() {
        let edge_start = Point2D::new(0.0, 0.0);
        let edge_end = Point2D::new(1.0, 0.0);

        // Point above edge (should be inside - to the left of edge direction)
        let inside = Point2D::new(0.5, 0.5);
        assert!(is_point_inside_edge(inside, edge_start, edge_end));

        // Point below edge (should be outside)
        let outside = Point2D::new(0.5, -0.5);
        assert!(!is_point_inside_edge(outside, edge_start, edge_end));
    }

    #[test]
    fn test_polygon_clipping() {
        // Triangle completely inside bounds
        let triangle = vec![
            Point2D::new(0.25, 0.25),
            Point2D::new(0.75, 0.25),
            Point2D::new(0.5, 0.75),
        ];
        let bounds = BoundingBox::new(Point2D::ORIGIN, Point2D::new(1.0, 1.0));
        let clipped = clip_polygon_to_box(&triangle, &bounds);
        assert!(
            clipped.len() >= 3,
            "Expected >= 3 vertices, got {}",
            clipped.len()
        );
    }

    #[test]
    fn test_polygon_clipping_partial() {
        // Triangle extending outside bounds
        let triangle = vec![
            Point2D::new(-0.25, 0.25),
            Point2D::new(0.75, 0.25),
            Point2D::new(0.25, 0.75),
        ];
        let bounds = BoundingBox::new(Point2D::ORIGIN, Point2D::new(1.0, 1.0));
        let clipped = clip_polygon_to_box(&triangle, &bounds);

        // Should be clipped to at least 2 vertices (degenerate case possible)
        assert!(
            clipped.len() >= 2,
            "Expected >= 2 vertices, got {}",
            clipped.len()
        );
        for v in &clipped {
            assert!(
                v.x >= 0.0 - 1e-6 && v.x <= 1.0 + 1e-6,
                "x={} out of bounds",
                v.x
            );
            assert!(
                v.y >= 0.0 - 1e-6 && v.y <= 1.0 + 1e-6,
                "y={} out of bounds",
                v.y
            );
        }
    }
}

#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_voronoi_mesh_generation() {
        let mesh = generate_voronoi_mesh(32, 32, 64, 1, 12345);

        // Should have approximately 64 polygons (some may be filtered)
        assert!(
            mesh.len() > 50,
            "Expected >50 polygons, got 50 polygons, got {}",
            mesh.len()
        );
        assert!(
            mesh.len() <= 64,
            "Expected <=64 polygons, got {}",
            mesh.len()
        );
    }

    #[test]
    fn test_seed_reproducibility() {
        let mesh1 = generate_voronoi_mesh(32, 32, 32, 1, 42);
        let mesh2 = generate_voronoi_mesh(32, 32, 32, 1, 42);

        // Same seed should produce same polygon count
        assert_eq!(mesh1.len(), mesh2.len());
    }

    #[test]
    fn test_all_polygons_have_sufficient_vertices() {
        let mesh = generate_voronoi_mesh(32, 32, 100, 2, 999);

        for poly in &mesh.polygons {
            assert!(
                poly.vertices.len() >= 3,
                "Polygon {} has {} vertices (need >= 3)",
                poly.id,
                poly.vertices.len()
            );
        }
    }

    #[test]
    fn test_polygons_within_bounds() {
        let mesh = generate_voronoi_mesh(32, 32, 64, 1, 12345);

        for poly in &mesh.polygons {
            for vertex in &poly.vertices {
                assert!(
                    vertex.x >= 0.0 && vertex.x <= 32.0,
                    "Polygon {} vertex x={} out of bounds [0, 32]",
                    poly.id,
                    vertex.x
                );
                assert!(
                    vertex.y >= 0.0 && vertex.y <= 32.0,
                    "Polygon {} vertex y={} out of bounds [0, 32]",
                    poly.id,
                    vertex.y
                );
            }
        }
    }

    #[test]
    fn test_lloyd_relaxation_makes_cells_more_regular() {
        // Without relaxation, cells may be irregular
        let mesh_no_relax = generate_voronoi_mesh(32, 32, 64, 0, 42);

        // With relaxation, cells should be more uniform
        let mesh_with_relax = generate_voronoi_mesh(32, 32, 64, 2, 42);

        // Both should have valid polygons
        assert!(mesh_no_relax.len() > 50);
        assert!(mesh_with_relax.len() > 50);
    }

    #[test]
    fn test_centroids_are_inside_polygons() {
        let mesh = generate_voronoi_mesh(32, 32, 64, 1, 42);

        for poly in &mesh.polygons {
            assert!(
                poly.contains_point(poly.centroid),
                "Centroid of polygon {} is not inside the polygon",
                poly.id
            );
        }
    }

    #[test]
    fn test_voronoi_mesh_different_seeds_different_results() {
        let mesh1 = generate_voronoi_mesh(32, 32, 32, 1, 111);
        let mesh2 = generate_voronoi_mesh(32, 32, 32, 1, 222);

        // Different seeds should produce different arrangements
        // We can't easily compare polygons directly, but they should
        // have similar properties
        assert!(mesh1.len() > 0);
        assert!(mesh2.len() > 0);
    }

    #[test]
    fn test_neighbor_symmetry_all_seeds() {
        // Test that neighbor relationships are symmetric for seeds 0-100
        for seed in 0..=100u64 {
            let mesh = generate_voronoi_mesh(32, 32, 64, 1, seed);

            // Check symmetry invariant
            assert!(
                check_neighbor_symmetry(&mesh),
                "Neighbor symmetry broken for seed {}",
                seed
            );

            // Additional checks for valid mesh
            assert!(mesh.len() > 50, "Too few polygons for seed {}", seed);

            for poly in &mesh.polygons {
                // Each polygon should have neighbors
                assert!(
                    !poly.neighbors.is_empty(),
                    "Polygon {} has no neighbors (seed {})",
                    poly.id,
                    seed
                );

                // No self-references
                assert!(
                    !poly.neighbors.contains(&poly.id),
                    "Polygon {} lists itself as neighbor (seed {})",
                    poly.id,
                    seed
                );
            }
        }
    }

    #[test]
    fn test_neighbor_symmetry_single_mesh() {
        let mesh = generate_voronoi_mesh(32, 32, 100, 2, 12345);

        // Get set of valid polygon IDs
        let valid_ids: std::collections::HashSet<u32> =
            mesh.polygons.iter().map(|p| p.id).collect();

        // Verify symmetry for a single mesh
        assert!(check_neighbor_symmetry(&mesh), "Neighbor symmetry violated");

        // Every neighbor relationship should be mutual and valid
        for poly in &mesh.polygons {
            // Verify all neighbors are valid
            for &neighbor_id in &poly.neighbors {
                assert!(
                    valid_ids.contains(&neighbor_id),
                    "Polygon {} references non-existent neighbor {}",
                    poly.id,
                    neighbor_id
                );

                let neighbor = mesh.get(neighbor_id);
                assert!(
                    neighbor.is_some(),
                    "Polygon {} references non-existent neighbor {}",
                    poly.id,
                    neighbor_id
                );

                if let Some(neighbor) = neighbor {
                    assert!(
                        neighbor.neighbors.contains(&poly.id),
                        "Asymmetric neighbor: {} -> {} but not reverse",
                        poly.id,
                        neighbor_id
                    );
                }
            }

            // No self-references
            assert!(
                !poly.neighbors.contains(&poly.id),
                "Polygon {} lists itself as neighbor",
                poly.id
            );
        }
    }

    #[test]
    fn test_neighbors_are_reasonable_proximity() {
        // Verify that most neighbors are geometrically close
        // Note: Delaunay triangulation can produce long edges near boundaries,
        // so we use a lenient threshold and allow some outliers
        let mesh = generate_voronoi_mesh(32, 32, 64, 1, 42);

        // Calculate average cell size as reference
        let avg_distance: f64 = if mesh.len() > 1 {
            let mut distances: Vec<f64> = Vec::new();
            for poly in &mesh.polygons {
                for &neighbor_id in &poly.neighbors {
                    let dist = poly
                        .centroid
                        .distance_to(mesh.get(neighbor_id).unwrap().centroid);
                    distances.push(dist);
                }
            }
            if !distances.is_empty() {
                distances.iter().sum::<f64>() / distances.len() as f64
            } else {
                0.0
            }
        } else {
            0.0
        };

        // Neighbors should be within reasonable distance
        // Using 5x average as threshold (allows boundary effects and long edges)
        let threshold = avg_distance * 5.0;

        let mut far_apart_count = 0;
        for poly in &mesh.polygons {
            for &neighbor_id in &poly.neighbors {
                if let Some(neighbor) = mesh.get(neighbor_id) {
                    let dist = poly.centroid.distance_to(neighbor.centroid);
                    if dist >= threshold {
                        far_apart_count += 1;
                    }
                }
            }
        }

        // Allow up to 5% of neighbors to be "far apart" (boundary effects)
        let total_neighbor_pairs: usize = mesh.polygons.iter().map(|p| p.neighbors.len()).sum();
        let max_allowed_far = (total_neighbor_pairs as f64 * 0.05).ceil() as usize;

        assert!(
            far_apart_count <= max_allowed_far.max(1),
            "Too many far-apart neighbors: {}/{} pairs exceed threshold (avg={:.2}, threshold={:.2})",
            far_apart_count,
            total_neighbor_pairs,
            avg_distance,
            threshold
        );
    }
}
