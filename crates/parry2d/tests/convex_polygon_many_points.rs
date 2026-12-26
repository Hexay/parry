use parry2d::math::{Real, Vector};
use parry2d::shape::ConvexPolygon;
use std::f64::consts::PI;

fn circle(num_points: usize) -> Vec<Vector> {
    (0..num_points)
        .map(|i| {
            let (sin, cos) = (2.0 * PI * i as f64 / num_points as f64).sin_cos();
            Vector::new(cos as Real, sin as Real)
        })
        .collect()
}

#[test]
fn round_polygons_with_many_points() {
    for num_points in [100, 230, 240, 500, 2000] {
        let points = circle(num_points);
        for polygon in [
            ConvexPolygon::from_convex_polyline(points.clone()),
            ConvexPolygon::from_convex_hull(&points),
        ] {
            let polygon = polygon.expect("the points form a valid polygon");
            let points = polygon.points();
            assert!(points.len() >= 100);

            let mut area = 0.0;
            for i1 in 0..points.len() {
                let (a, b) = (points[i1], points[(i1 + 1) % points.len()]);
                area += (a.x * b.y - a.y * b.x) / 2.0;
                assert!((b - a).normalize().dot(polygon.normals()[i1]).abs() < 1.0e-3);
            }
            assert!((area - PI as Real).abs() < 0.005, "{num_points}: {area}");
        }
    }
}
