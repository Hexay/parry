use parry2d::math::Vector;
use parry2d::shape::ConvexPolygon;

#[test]
fn normals_are_orthogonal_to_the_scaled_edges() {
    let points = vec![Vector::ZERO, Vector::new(1.0, 0.0), Vector::new(0.0, 1.0)];
    let triangle = ConvexPolygon::from_convex_polyline(points).unwrap();
    let scaled = triangle.scaled(Vector::new(4.0, 0.5)).unwrap();
    let rebuilt = ConvexPolygon::from_convex_polyline(scaled.points().to_vec()).unwrap();

    for (n1, n2) in scaled.normals().iter().zip(rebuilt.normals()) {
        assert!((*n1 - *n2).length() < 1.0e-5, "{n1:?}, expected {n2:?}");
    }
}
