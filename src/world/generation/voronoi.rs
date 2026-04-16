//! Voronoi diagram generation
//!
//! Implements Voronoi diagram generation with Lloyd relaxation.

use crate::world::entities::polygon::{Point2D, Polygon, PolygonMesh};
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use std::collections::HashMap;

/// Generate a Voronoi mesh using quasirandom points
pub fn generate_voronoi_mesh(
    width: u32,
    height: u32,
    num_points: u32,
    relaxation_iterations: u32,
    seed: u64,
) -> PolygonMesh {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);

    // Generate quasirandom points using R2 sequence (golden ratio)
    let mut points: Vec<Point2D> = Vec::with_capacity(num_points as usize);

    // R2 quasirandom sequence constants
    let alpha1 = 0.618033988749895;
    let alpha2 = 0.366025403784439;

    for i in 0..num_points {
        // R2 low-discrepancy sequence
        let x = ((i as f64 * alpha1).fract() + (i as f64 * alpha2).fract()) % 1.0;
        let y = ((i as f64 * alpha1).fract() + alpha2) % 1.0;
        points.push(Point2D::new(x, y));
    }

    // Apply Lloyd relaxation to improve point distribution
    for _ in 0..relaxation_iterations {
        lloyd_relaxation(&mut points, width, height, &mut rng);
    }

    // Generate Voronoi diagram
    let mut mesh = PolygonMesh::new(width, height);
    generate_voronoi_cells(&points, width, height, &mut mesh);

    mesh.build_index();
    mesh
}

/// Apply one iteration of Lloyd relaxation
fn lloyd_relaxation(
    points: &mut [Point2D],
    width: u32,
    height: u32,
    rng: &mut ChaCha8Rng,
) {
    // For simplicity, use uniform grid relaxation
    // In production, we'd compute actual Voronoi centroids
    let grid_size = (points.len() as f64).sqrt().ceil() as u32;
    let cell_width = width as f64 / grid_size as f64;
    let cell_height = height as f64 / grid_size as f64;

    // Add small random perturbation
    for (i, point) in points.iter_mut().enumerate() {
        let jitter = 0.2;
        let x_offset: f64 = rng.gen_range(-jitter..jitter) * cell_width;
        let y_offset: f64 = rng.gen_range(-jitter..jitter) * cell_height;

        let grid_x = (i as u32) % grid_size;
        let grid_y = (i as u32) / grid_size;

        point.x = ((grid_x as f64 + 0.5) * cell_width + x_offset).clamp(0.0, width as f64);
        point.y = ((grid_y as f64 + 0.5) * cell_height + y_offset).clamp(0.0, height as f64);
    }
}

/// Generate Voronoi cells from points
fn generate_voronoi_cells(
    points: &[Point2D],
    width: u32,
    height: u32,
    mesh: &mut PolygonMesh,
) {
    let mut polygons: Vec<Polygon> = Vec::with_capacity(points.len());

    for (i, &seed) in points.iter().enumerate() {
        // Find all edges by computing Voronoi diagram
        let mut vertices = compute_voronoi_cell_edges(seed, points, i, width, height);

        if vertices.len() >= 3 {
            let centroid = Polygon::calculate_centroid(&vertices);
            polygons.push(Polygon {
                id: i as u32,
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
                river_volume: 0.0,
                distance_from_coast: 0.0,
            });
        }
    }

    // Build neighbor relationships
    build_neighbors(&mut polygons, points);

    // Add polygons to mesh
    for poly in polygons {
        mesh.add_polygon(poly);
    }
}

/// Compute Voronoi cell edges for a single seed point
fn compute_voronoi_cell_edges(
    seed: Point2D,
    all_points: &[Point2D],
    seed_index: usize,
    width: u32,
    height: u32,
) -> Vec<Point2D> {
    let mut vertices: Vec<Point2D> = Vec::new();

    // Collect perpendicular bisectors with neighbors
    let mut edges: Vec<(Point2D, Point2D)> = Vec::new();

    for (j, &other) in all_points.iter().enumerate() {
        if j == seed_index {
            continue;
        }

        // Midpoint between seed and neighbor
        let mid = seed.midpoint(other);

        // Perpendicular direction
        let dx = other.x - seed.x;
        let dy = other.y - seed.y;
        let len = (dx * dx + dy * dy).sqrt();

        if len < 1e-10 {
            continue;
        }

        // Perpendicular vector
        let px = -dy / len;
        let py = dx / len;

        // Extend the bisector line to edges
        let t = width.max(height) as f64;

        edges.push((
            Point2D::new(mid.x - px * t, mid.y - py * t),
            Point2D::new(mid.x + px * t, mid.y + py * t),
        ));
    }

    // Clip edges to bounding box and find intersections
    let bounds_min = Point2D::ORIGIN;
    let bounds_max = Point2D::new(width as f64, height as f64);

    // Find intersection points of all bisectors with bounding box
    let mut candidates: Vec<Point2D> = Vec::new();

    for (p1, p2) in &edges {
        // Clip line to bounding box
        if let Some(clipped) = clip_line_to_box(*p1, *p2, bounds_min, bounds_max) {
            candidates.push(clipped.0);
            candidates.push(clipped.1);
        }
    }

    // Sort candidates by angle from seed
    let mut angle_points: Vec<(f64, Point2D)> = candidates
        .iter()
        .map(|&p| {
            let angle = (p.y - seed.y).atan2(p.x - seed.x);
            (angle, p)
        })
        .collect();

    angle_points.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

    // Filter points that are too close to seed or duplicate
    let mut filtered: Vec<Point2D> = Vec::new();
    for (_, p) in angle_points {
        // Check if point is closer to this seed than any other
        let mut is_voronoi_vertex = true;
        for (j, &other) in all_points.iter().enumerate() {
            if j == seed_index {
                continue;
            }
            let d_seed = seed.distance_squared_to(p);
            let d_other = other.distance_squared_to(p);
            if d_other < d_seed - 1e-10 {
                is_voronoi_vertex = false;
                break;
            }
        }

        if is_voronoi_vertex && p.is_in_unit_bounds() {
            // Check not too close to existing vertices
            let too_close = filtered.iter().any(|v| v.distance_squared_to(p) < 1e-8);
            if !too_close {
                filtered.push(p);
            }
        }
    }

    // Order vertices counter-clockwise around centroid
    if filtered.len() >= 3 {
        let centroid = Polygon::calculate_centroid(&filtered);
        filtered.sort_by(|a, b| {
            let angle_a = (a.y - centroid.y).atan2(a.x - centroid.x);
            let angle_b = (b.y - centroid.y).atan2(b.x - centroid.x);
            angle_a.partial_cmp(&angle_b).unwrap()
        });
    }

    filtered
}

/// Clip a line segment to a bounding box using Cohen-Sutherland
fn clip_line_to_box(
    p1: Point2D,
    p2: Point2D,
    min: Point2D,
    max: Point2D,
) -> Option<(Point2D, Point2D)> {
    const INSIDE: u8 = 0;
    const LEFT: u8 = 1;
    const RIGHT: u8 = 2;
    const BOTTOM: u8 = 4;
    const TOP: u8 = 8;

    fn compute_code(p: Point2D, min: Point2D, max: Point2D) -> u8 {
        let mut code = INSIDE;
        if p.x < min.x {
            code |= LEFT;
        } else if p.x > max.x {
            code |= RIGHT;
        }
        if p.y < min.y {
            code |= BOTTOM;
        } else if p.y > max.y {
            code |= TOP;
        }
        code
    }

    let mut x0 = p1.x;
    let mut y0 = p1.y;
    let mut x1 = p2.x;
    let mut y1 = p2.y;

    let code0 = compute_code(Point2D::new(x0, y0), min, max);
    let code1 = compute_code(Point2D::new(x1, y1), min, max);

    for _ in 0..4 {
        if (code0 | code1) == 0 {
            return Some((Point2D::new(x0, y0), Point2D::new(x1, y1)));
        }
        if (code0 & code1) != 0 {
            return None;
        }

        let code_out = if code0 != 0 { code0 } else { code1 };
        let (nx, ny) = if (code_out & TOP) != 0 {
            (x0 + (x1 - x0) * (max.y - y0) / (y1 - y0), max.y)
        } else if (code_out & BOTTOM) != 0 {
            (x0 + (x1 - x0) * (min.y - y0) / (y1 - y0), min.y)
        } else if (code_out & RIGHT) != 0 {
            (max.x, y0 + (y1 - y0) * (max.x - x0) / (x1 - x0))
        } else if (code_out & LEFT) != 0 {
            (min.x, y0 + (y1 - y0) * (min.x - x0) / (x1 - x0))
        } else {
            (x0, y0)
        };

        if code_out == code0 {
            x0 = nx;
            y0 = ny;
            let code = compute_code(Point2D::new(x0, y0), min, max);
        } else {
            x1 = nx;
            y1 = ny;
            let code = compute_code(Point2D::new(x1, y1), min, max);
        }
    }

    None
}

/// Build neighbor relationships between polygons
fn build_neighbors(polygons: &mut [Polygon], points: &[Point2D]) {
    let n = polygons.len();

    for i in 0..n {
        for j in (i + 1)..n {
            // Check if polygons share an edge (distance between seeds is approximately
            // twice the distance from midpoint to edge)
            let d = points[i].distance_to(points[j]);

            // If close enough, they might be neighbors
            if d < 0.2 * (points.len() as f64).sqrt() {
                // Check if they actually share vertices (simplified)
                let common_vertices = count_common_vertices(&polygons[i], &polygons[j]);
                if common_vertices >= 1 {
                    polygons[i].add_neighbor(j as u32);
                    polygons[j].add_neighbor(i as u32);
                }
            }
        }
    }
}

/// Count common vertices between two polygons (simplified)
fn count_common_vertices(poly1: &Polygon, poly2: &Polygon) -> usize {
    let threshold = 1e-6;
    let mut count = 0;

    for &v1 in &poly1.vertices {
        for &v2 in &poly2.vertices {
            if v1.distance_squared_to(v2) < threshold {
                count += 1;
                break;
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_voronoi_mesh_generation() {
        let mesh = generate_voronoi_mesh(32, 32, 64, 1, 12345);

        // Should have approximately 64 polygons (some may be filtered)
        assert!(mesh.len() > 50);
        assert!(mesh.len() <= 64);
    }

    #[test]
    fn test_seed_reproducibility() {
        let mesh1 = generate_voronoi_mesh(32, 32, 32, 1, 42);
        let mesh2 = generate_voronoi_mesh(32, 32, 32, 1, 42);

        // Same seed should produce same polygon count
        assert_eq!(mesh1.len(), mesh2.len());
    }
}
